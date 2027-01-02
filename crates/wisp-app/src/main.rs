mod startup;
#[cfg(windows)]
mod window;

use std::env;
use std::process::ExitCode;

use startup::Startup;

fn main() -> ExitCode {
    match startup::parse(env::args_os().skip(1)) {
        #[cfg(windows)]
        Startup::Desktop => return window::run(),
        #[cfg(not(windows))]
        Startup::Desktop => println!("Wisp Desktop (development build)"),
        Startup::SmokeTest => println!("Wisp startup OK"),
        Startup::InvalidUsage => {
            eprintln!("Usage: wisp [--smoke-test]");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
