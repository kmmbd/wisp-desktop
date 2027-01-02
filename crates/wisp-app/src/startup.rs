use std::ffi::OsString;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Startup {
    Desktop,
    SmokeTest,
    InvalidUsage,
}

/// Parse arguments after the executable name without initializing graphics.
pub(crate) fn parse(args: impl IntoIterator<Item = OsString>) -> Startup {
    let mut args = args.into_iter();
    match (args.next(), args.next()) {
        (None, None) => Startup::Desktop,
        (Some(flag), None) if flag == "--smoke-test" => Startup::SmokeTest,
        _ => Startup::InvalidUsage,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_arguments_select_desktop() {
        assert_eq!(parse([]), Startup::Desktop);
    }

    #[test]
    fn smoke_flag_selects_headless_startup() {
        assert_eq!(parse(["--smoke-test".into()]), Startup::SmokeTest);
    }

    #[test]
    fn unknown_arguments_are_rejected() {
        assert_eq!(parse(["--unknown".into()]), Startup::InvalidUsage);
    }

    #[test]
    fn smoke_flag_must_be_the_only_argument() {
        let args = ["--smoke-test".into(), "extra".into()];
        assert_eq!(parse(args), Startup::InvalidUsage);
    }
}
