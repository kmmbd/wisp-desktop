use std::process::Command;

#[test]
fn no_arguments_report_the_development_build_and_exit() {
    let output = Command::new(env!("CARGO_BIN_EXE_wisp"))
        .output()
        .expect("failed to launch Wisp");

    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"Wisp Desktop (development build)\n");
    assert!(output.stderr.is_empty(), "{output:?}");
}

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
    let output = Command::new(env!("CARGO_BIN_EXE_wisp"))
        .arg("--unknown")
        .output()
        .expect("failed to launch Wisp");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}
