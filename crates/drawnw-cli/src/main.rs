//! `drawnw-check` — command-line front end for the drawnw checker.
//!
//! Exit codes: 0 = no problems, 1 = violations found, 2 = I/O or usage error.

use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser, ValueEnum};
use drawnw::check::{check, render, Lang, RenderedDiagnostic};
use serde::Serialize;

#[derive(Parser)]
#[command(
    name = "drawnw-check",
    version,
    about = "Validate drawnw files against the schema and the semantic constraints (docs/spec.md)",
    after_help = "Exit status: 0 = no problems, 1 = violations found, 2 = I/O or usage error"
)]
struct Cli {
    /// Files to check. Use `-` (at most once) to read from standard input.
    #[arg(
        required_unless_present = "print_schema",
        conflicts_with = "print_schema"
    )]
    files: Vec<PathBuf>,

    /// Output format.
    #[arg(long, value_enum, default_value_t = Format::Human)]
    format: Format,

    /// Message language (default: from the system locale).
    #[arg(long, value_enum, default_value_t = LangArg::Auto)]
    lang: LangArg,

    /// When to use colors in human output.
    #[arg(long, value_enum, default_value_t = ColorArg::Auto)]
    color: ColorArg,

    /// Print the embedded JSON Schema (as JSON) and exit.
    #[arg(long)]
    print_schema: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Human,
    Json,
}

#[derive(Clone, Copy, ValueEnum)]
enum LangArg {
    Auto,
    Ja,
    En,
}

#[derive(Clone, Copy, ValueEnum)]
enum ColorArg {
    Auto,
    Always,
    Never,
}

#[derive(Serialize)]
struct JsonOutput<'a> {
    files: Vec<JsonFile<'a>>,
    error_count: usize,
    warning_count: usize,
}

#[derive(Serialize)]
struct JsonFile<'a> {
    path: &'a str,
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    io_error: Option<String>,
    diagnostics: Vec<RenderedDiagnostic>,
}

fn resolve_lang(arg: LangArg) -> Lang {
    match arg {
        LangArg::Ja => Lang::Ja,
        LangArg::En => Lang::En,
        LangArg::Auto => {
            // LC_ALL / LC_MESSAGES / LANG take precedence (sys-locale ignores them on some platforms).
            for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
                if let Ok(v) = std::env::var(var) {
                    if !v.is_empty() && v != "C" && v != "POSIX" {
                        return Lang::from_tag(&v);
                    }
                }
            }
            sys_locale::get_locale().map_or(Lang::En, |l| Lang::from_tag(&l))
        }
    }
}

fn read_input(path: &PathBuf) -> io::Result<String> {
    let bytes = if path.as_os_str() == "-" {
        let mut buf = Vec::new();
        io::stdin().read_to_end(&mut buf)?;
        buf
    } else {
        std::fs::read(path)?
    };
    String::from_utf8(bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

fn io_error_message(path: &str, err: &io::Error, lang: Lang) -> String {
    match lang {
        Lang::Ja => format!("{path} を読み込めません: {err}"),
        Lang::En => format!("cannot read {path}: {err}"),
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    // stdin can be read only once; a second `-` would be checked as an empty file.
    if cli.files.iter().filter(|p| p.as_os_str() == "-").count() > 1 {
        Cli::command()
            .error(
                ErrorKind::ArgumentConflict,
                "`-` (stdin) can be given only once",
            )
            .exit();
    }
    let lang = resolve_lang(cli.lang);

    if cli.print_schema {
        let json =
            serde_json::to_string_pretty(drawnw::check::schema_json()).expect("serializable");
        println!("{json}");
        return ExitCode::SUCCESS;
    }

    let color_choice = match cli.color {
        ColorArg::Auto if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) => {
            anstream::ColorChoice::Never
        }
        ColorArg::Auto => anstream::ColorChoice::Auto,
        ColorArg::Always => anstream::ColorChoice::Always,
        ColorArg::Never => anstream::ColorChoice::Never,
    };
    // Emit ANSI codes unconditionally; AutoStream strips them (or converts them on legacy
    // Windows consoles) according to `color_choice` and whether stdout is a terminal.
    let style = render::Style {
        color: !matches!(color_choice, anstream::ColorChoice::Never),
    };
    let mut stdout = anstream::AutoStream::new(io::stdout().lock(), color_choice);
    let mut stderr = anstream::AutoStream::new(io::stderr().lock(), color_choice);

    let names: Vec<String> = cli
        .files
        .iter()
        .map(|p| {
            if p.as_os_str() == "-" {
                "<stdin>".to_string()
            } else {
                p.display().to_string()
            }
        })
        .collect();

    // Files that could be read; unreadable ones are reported separately and not counted.
    let mut checked = 0;
    let mut error_count = 0;
    let mut warning_count = 0;
    let mut io_failed = false;
    let mut json_files = Vec::new();
    let mut first_output = true;

    for (path, name) in cli.files.iter().zip(&names) {
        let src = match read_input(path) {
            Ok(s) => s,
            Err(e) => {
                io_failed = true;
                let message = io_error_message(name, &e, lang);
                match cli.format {
                    Format::Human => {
                        let _ = writeln!(stderr, "{}: {message}", style_error(style));
                    }
                    Format::Json => json_files.push(JsonFile {
                        path: name,
                        ok: false,
                        io_error: Some(message),
                        diagnostics: Vec::new(),
                    }),
                }
                continue;
            }
        };

        checked += 1;
        let report = check(&src);
        error_count += report.error_count();
        warning_count += report.warning_count();
        match cli.format {
            Format::Human => {
                if !report.diagnostics.is_empty() {
                    if !first_output {
                        let _ = writeln!(stdout);
                    }
                    first_output = false;
                    let _ = write!(
                        stdout,
                        "{}",
                        render::report(&report, &src, name, lang, style)
                    );
                }
            }
            Format::Json => json_files.push(JsonFile {
                path: name,
                ok: report.is_ok(),
                io_error: None,
                diagnostics: report.to_rendered(lang),
            }),
        }
    }

    match cli.format {
        Format::Human => {
            if !first_output {
                let _ = writeln!(stdout);
            }
            let _ = writeln!(
                stderr,
                "{}",
                render::summary(checked, error_count, warning_count, lang)
            );
        }
        Format::Json => {
            let out = JsonOutput {
                files: json_files,
                error_count,
                warning_count,
            };
            let _ = writeln!(
                stdout,
                "{}",
                serde_json::to_string_pretty(&out).expect("serializable")
            );
        }
    }
    let _ = stdout.flush();

    if io_failed {
        ExitCode::from(2)
    } else if error_count > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn style_error(style: render::Style) -> &'static str {
    if style.color {
        "\x1b[1;31merror\x1b[0m"
    } else {
        "error"
    }
}
