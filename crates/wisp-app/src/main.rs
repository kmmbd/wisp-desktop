mod startup;

use std::env;
use std::process::ExitCode;

use startup::Startup;

fn main() -> ExitCode {
    match startup::parse(env::args_os().skip(1)) {
        Startup::Desktop => {
            // P0.2a: link the Windows factory without initializing GPUI.
            #[cfg(windows)]
            {
                let factory: fn() -> gpui::Application = gpui_platform::application;
                std::hint::black_box(factory);
            }
            println!("Wisp Desktop (development build)");
        }
        Startup::SmokeTest => println!("Wisp startup OK"),
        Startup::InvalidUsage => {
            eprintln!("Usage: wisp [--smoke-test]");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
