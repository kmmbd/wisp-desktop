use std::process::Command;

#[test]
fn smoke_test_reports_readiness_and_exits_successfully() {
    let output = Command::new(env!("CARGO_BIN_EXE_wisp"))
        .arg("--smoke-test")
        .output()
        .expect("failed to launch Wisp");

    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"Wisp startup OK\n");
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn unknown_option_does_not_report_success() {
    assert_invalid_usage(&["--unknown"]);
}

#[test]
fn extra_arguments_do_not_trigger_smoke_mode() {
    assert_invalid_usage(&["--smoke-test", "extra"]);
}

fn assert_invalid_usage(args: &[&str]) {
    let output = Command::new(env!("CARGO_BIN_EXE_wisp"))
        .args(args)
        .output()
        .expect("failed to launch Wisp");

    assert!(!output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert_eq!(output.stderr, b"Usage: wisp [--smoke-test]\n");
}
