//! Fixture-driven tests.
//!
//! - `fixtures/valid/*.yaml` must produce no diagnostics.
//! - `fixtures/invalid/*.yaml` start with `# expect: RULE, RULE, ...`; the sorted list of
//!   reported rule IDs must match exactly.

use std::fs;
use std::path::{Path, PathBuf};

use drawnw_core::{check, render, Lang};

fn yaml_files(dir: &str) -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(dir);
    let mut files: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "yaml"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no fixtures in {}", dir.display());
    files
}

fn dump(path: &Path, src: &str) -> String {
    let report = check(src);
    render::report(
        &report,
        src,
        &path.display().to_string(),
        Lang::En,
        render::Style::default(),
    )
}

#[test]
fn valid_fixtures_pass() {
    for path in yaml_files("valid") {
        let src = fs::read_to_string(&path).unwrap();
        let report = check(&src);
        assert!(
            report.diagnostics.is_empty(),
            "{} should be valid:\n{}",
            path.display(),
            dump(&path, &src)
        );
    }
}

#[test]
fn invalid_fixtures_report_expected_rules() {
    for path in yaml_files("invalid") {
        let src = fs::read_to_string(&path).unwrap();
        let header = src.lines().next().unwrap_or_default();
        let expected = header
            .strip_prefix("# expect:")
            .unwrap_or_else(|| panic!("{} lacks an `# expect:` header", path.display()));
        let mut expected: Vec<&str> = expected.split(',').map(str::trim).collect();
        expected.sort();

        let report = check(&src);
        let mut actual: Vec<&str> = report.diagnostics.iter().map(|d| d.rule).collect();
        actual.sort();
        assert_eq!(
            actual,
            expected,
            "{}:\n{}",
            path.display(),
            dump(&path, &src)
        );

        for d in &report.diagnostics {
            assert!(
                d.span.is_some(),
                "{}: diagnostic without span: {d:?}",
                path.display()
            );
            for lang in [Lang::En, Lang::Ja] {
                assert!(!d.message(lang).is_empty());
            }
        }
    }
}

#[test]
fn file_name_prefix_matches_first_expected_rule() {
    for path in yaml_files("invalid") {
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let prefix = name.split('_').next().unwrap();
        let src = fs::read_to_string(&path).unwrap();
        let first = src
            .lines()
            .next()
            .and_then(|l| l.strip_prefix("# expect:"))
            .and_then(|l| l.split(',').next())
            .map(str::trim);
        assert_eq!(
            first,
            Some(prefix),
            "{name}: file name prefix {prefix} must be the first expected rule"
        );
    }
}

#[test]
fn unquoted_version_gets_a_hint() {
    let report = check("drawnw: 0.1\nnetwork: { name: t }\n");
    assert_eq!(report.diagnostics.len(), 1);
    assert!(report.diagnostics[0]
        .message(Lang::En)
        .contains("without quotes"));
}

#[test]
fn bom_and_crlf_are_accepted() {
    let src = "\u{feff}drawnw: \"0.1\"\r\nnetwork:\r\n  name: t\r\n";
    assert!(check(src).diagnostics.is_empty());
}
