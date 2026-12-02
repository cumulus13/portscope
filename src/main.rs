//! `portscope` binary entry point. All logic lives in the library crate.

use std::process::ExitCode;

fn main() -> ExitCode {
    portscope::run(std::env::args_os())
}
