//! These invocations stop before HTTP; no network or data fixture is needed.
use std::process::Command;

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_vergabe-suche"))
}

#[test]
fn help_and_invalid_arguments_are_offline_and_explicit() {
    let help = cli().arg("--help").output().unwrap();
    assert!(help.status.success());
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(help.contains("Ein Tagesexport") && help.contains("Suchbegriff bleibt lokal"));
    for args in [
        vec![],
        vec!["2026-12-22"],
        vec!["2026-12-22", "a", "b"],
        vec!["2099-12-22", "a"],
        vec!["2026-02-30", "a"],
        vec!["2026-12-22", ""],
        vec!["2026-12-22", "a\nb"],
    ] {
        let out = cli().args(args).output().unwrap();
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        assert!(
            String::from_utf8(out.stderr)
                .unwrap()
                .starts_with("Fehler: ")
        );
    }
}

#[cfg(unix)]
#[test]
fn invalid_utf8_is_an_error_without_panic_or_network() {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    let output = cli().arg(OsString::from_vec(vec![0xff])).output().unwrap();
    assert!(!output.status.success());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("UTF-8"));
    assert!(!error.contains("panicked"));
    assert!(output.stdout.is_empty());
}
