// CLI orchestration module

pub mod args;
pub mod io;

use anyhow::{Context, Result};
use clap::Parser;
use std::fs::File;
use std::io::{Read, Write, stdout};
use std::process::ExitCode;

use crate::core::{serialize_table, Table};
use crate::core::merge::merge_tables;
use crate::encoding::{convert_to_utf8, detect_encoding};
use crate::format::FormatRegistry;

/// Run the CLI application
pub fn run() -> Result<ExitCode> {
    let args = crate::cli::args::Args::parse();
    args.validate()?;

    let registry = FormatRegistry::new();

    if !args.output {
        run_input_mode(&args, &registry)
    } else {
        run_output_mode(&args, &registry)
    }
}

/// Input mode: read files, merge, serialize to stdout as bincode
fn run_input_mode(args: &args::Args, registry: &FormatRegistry) -> Result<ExitCode> {
    let format_handler = registry.from_str(args.format.as_ref().unwrap())?;

    // Check if stdin is piped AND has data
    let stdin_piped = self::io::is_stdin_piped();

    // Start with empty table
    let mut merged_table: Table = Table::new();

    // Process stdin if piped
    if stdin_piped {
        let stdin_bytes = self::io::read_stdin()
            .context("Failed to read from stdin")?;

        // Only try to deserialize if there's actual data
        if !stdin_bytes.is_empty() {
            // Deserialize table from stdin (should be bincode from previous invocation)
            let stdin_table: Table = bincode::deserialize(&stdin_bytes)
                .context("Failed to deserialize table from stdin - ensure previous invocation used input mode")?;

            // Merge stdin table into our table
            merge_tables(&mut merged_table, &stdin_table);
        }
    }

    // Process files
    for file_path in &args.files {
        let mut file = File::open(file_path)
            .with_context(|| format!("Failed to open file: {}", file_path))?;

        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)
            .with_context(|| format!("Failed to read file: {}", file_path))?;

        // Detect or use specified encoding
        let encoding = if let Some(ref enc) = args.encoding {
            enc.clone()
        } else {
            detect_encoding(&buffer)
                .map_err(|e| anyhow::anyhow!("{}: {}", file_path, e))?
        };

        // Convert to UTF-8 if needed
        let content = if encoding.eq_ignore_ascii_case("utf-8") {
            String::from_utf8(buffer)
                .with_context(|| format!("File {} is not valid UTF-8", file_path))?
        } else {
            convert_to_utf8(&buffer, &encoding)
                .with_context(|| format!("Failed to convert file {} from encoding {}", file_path, encoding))?
        };

        // Read file with format handler - create a cursor for the content
        use std::io::Cursor;
        let mut cursor = Cursor::new(content.into_bytes());
        let file_table = format_handler.read(&mut cursor, &encoding)
            .with_context(|| format!("Failed to parse file {} as {} format", file_path, format_handler.name()))?;

        // Merge into accumulated table
        merge_tables(&mut merged_table, &file_table);
    }

    // Serialize merged table to stdout as bincode
    let serialized = serialize_table(&merged_table)
        .context("Failed to serialize table")?;

    let mut stdout_handle = stdout();
    stdout_handle.write_all(&serialized)
        .context("Failed to write to stdout")?;
    stdout_handle.flush()
        .context("Failed to flush stdout")?;

    Ok(ExitCode::SUCCESS)
}

/// Output mode: read serialized table from stdin, write formatted output to file, pass serialized table to stdout
fn run_output_mode(args: &args::Args, registry: &FormatRegistry) -> Result<ExitCode> {
    let format_handler = registry.from_str(args.format.as_ref().unwrap())?;

    // Check if stdin is piped
    let stdin_piped = self::io::is_stdin_piped();

    // Start with empty table if stdin not piped, or read from stdin if piped
    let table: Table = if stdin_piped {
        let stdin_bytes = self::io::read_stdin()
            .context("Failed to read from stdin")?;

        if stdin_bytes.is_empty() {
            Table::new()
        } else {
            bincode::deserialize(&stdin_bytes)
                .context("Failed to deserialize table from stdin - ensure input mode was used")?
        }
    } else {
        Table::new()
    };

    // Get output file path from args.files[0]
    let output_path = &args.files[0];

    // Open output file
    let mut output_file = File::create(output_path)
        .with_context(|| format!("Failed to create output file: {}", output_path))?;

    // Determine encoding (default to UTF-8)
    let encoding = args.encoding.as_deref().unwrap_or("utf-8");

    // Write formatted output to file
    format_handler.write(&table, &mut output_file, encoding)
        .with_context(|| format!("Failed to write output to {}", output_path))?;

    // Also write serialized table to stdout for pipelining
    let serialized = serialize_table(&table)
        .context("Failed to serialize table")?;

    let mut stdout_handle = stdout();
    stdout_handle.write_all(&serialized)
        .context("Failed to write serialized table to stdout")?;
    stdout_handle.flush()
        .context("Failed to flush stdout")?;

    Ok(ExitCode::SUCCESS)
}

