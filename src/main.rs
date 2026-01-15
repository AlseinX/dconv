use std::process::ExitCode;

// Private modules for binary-only compilation (Principle XI)
mod cli;
mod core;
mod encoding;
mod format;

/// Entry point for dconv CLI tool
///
/// Orchestrates command-line interface and delegates to CLI module
fn main() -> ExitCode {
    match cli::run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("Error: {}", e);
            ExitCode::FAILURE
        }
    }
}

