use std::path::PathBuf;
use std::process::Command;

fn fixture(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../drawnw-check/tests/fixtures")
        .join(rel)
}

fn run(args: &[&std::ffi::OsStr]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_drawnw-check"))
        .args(args)
        .env_remove("NO_COLOR")
        .output()
        .unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

#[test]
fn exit_code_0_for_valid_files() {
    let f = fixture("valid/minimal.yaml");
    let (code, stdout, stderr) = run(&["--lang".as_ref(), "en".as_ref(), f.as_os_str()]);
    assert_eq!(code, 0);
    assert!(stdout.is_empty());
    assert!(stderr.contains("no problems found"));
}

#[test]
fn warnings_are_shown_but_exit_code_stays_0() {
    let f = fixture("warning/W-1_undeclared_interface.yaml");
    let (code, stdout, stderr) = run(&["--lang".as_ref(), "en".as_ref(), f.as_os_str()]);
    assert_eq!(code, 0);
    assert!(stdout.contains("warning[W-1]"));
    assert!(stderr.contains("0 error(s), 1 warning(s)"));
}

#[test]
fn exit_code_1_for_violations_and_no_color_when_piped() {
    let f = fixture("invalid/R-1_unknown_area.yaml");
    let (code, stdout, _) = run(&["--lang".as_ref(), "ja".as_ref(), f.as_os_str()]);
    assert_eq!(code, 1);
    assert!(stdout.contains("error[R-1]: \"osaka\" は areas[].id に存在しません"));
    assert!(!stdout.contains('\x1b'));
}

#[test]
fn exit_code_2_for_missing_file_and_json_output() {
    let f = fixture("invalid/P-2_circuit_reused.yaml");
    let (code, stdout, _) = run(&[
        "--format".as_ref(),
        "json".as_ref(),
        f.as_os_str(),
        "does-not-exist.yaml".as_ref(),
    ]);
    assert_eq!(code, 2);
    let v: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(v["error_count"], 1);
    assert_eq!(v["files"][0]["diagnostics"][0]["rule"], "P-2");
    assert!(v["files"][1]["io_error"].is_string());
}

#[test]
fn summary_counts_only_files_that_could_be_read() {
    let f = fixture("valid/minimal.yaml");
    let (code, _, stderr) = run(&[
        "--lang".as_ref(),
        "en".as_ref(),
        f.as_os_str(),
        "does-not-exist.yaml".as_ref(),
    ]);
    assert_eq!(code, 2);
    assert!(stderr.contains("checked 1 file(s)"), "{stderr}");
}

#[test]
fn stdin_can_be_given_only_once() {
    let (code, stdout, stderr) = run(&["-".as_ref(), "-".as_ref()]);
    assert_eq!(code, 2);
    assert!(stdout.is_empty());
    assert!(stderr.contains("only once"), "{stderr}");
}

#[test]
fn print_schema_cannot_be_combined_with_files() {
    let f = fixture("invalid/R-1_unknown_area.yaml");
    let (code, stdout, _) = run(&["--print-schema".as_ref(), f.as_os_str()]);
    assert_eq!(code, 2);
    assert!(stdout.is_empty());
}
