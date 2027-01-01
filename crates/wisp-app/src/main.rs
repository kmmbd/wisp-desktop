use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    match (args.next(), args.next()) {
        (None, None) => {
            // P0.2a: link the Windows factory without initializing GPUI.
            #[cfg(windows)]
            {
                let factory: fn() -> gpui::Application = gpui_platform::application;
                std::hint::black_box(factory);
            }
            println!("Wisp Desktop (development build)");
        }
        (Some(flag), None) if flag == "--smoke-test" => println!("Wisp startup OK"),
        _ => {
            eprintln!("Usage: wisp [--smoke-test]");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
