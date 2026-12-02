//! `fport` alias binary: identical to `portscope`, kept so that
//! `fport 8080` works as a drop-in replacement for the old `fport.bat`.

use std::process::ExitCode;

fn main() -> ExitCode {
    portscope::run(std::env::args_os())
}
