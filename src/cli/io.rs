// Stdin/stdout piped detection logic

use std::io::{IsTerminal, Read};

/// Detect if stdin is piped (connected to a pipe)
pub fn is_stdin_piped() -> bool {
    !std::io::stdin().is_terminal()
}

/// Detect if stdout is piped (connected to a pipe)
pub fn is_stdout_piped() -> bool {
    !std::io::stdout().is_terminal()
}

/// Read all bytes from stdin
pub fn read_stdin() -> anyhow::Result<Vec<u8>> {
    let mut buffer = Vec::new();
    std::io::stdin().read_to_end(&mut buffer)
        .map_err(|e| anyhow::anyhow!("Failed to read from stdin: {}", e))?;
    Ok(buffer)
}
