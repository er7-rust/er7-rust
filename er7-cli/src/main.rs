//! The `er7` binary. Everything it does is in the library, [`er7_cli::run`].
#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    er7_cli::run()
}
