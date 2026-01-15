// Sogou TSV format implementation

use crate::core::{Entry, Table};
use crate::encoding::convert_to_utf8;
use crate::format::Format;
use anyhow::Context;
use std::io::{Read, Write};

/// Sogou TSV format handler
///
/// Format: TSV with 2 columns (value, code)
/// - Column 1: Value (the character/word to output)
/// - Column 2: Code (the input sequence)
/// - No weights supported
/// - No multiple values supported
pub struct SogouFormat;

impl Format for SogouFormat {
    fn name(&self) -> &str {
        "sogou"
    }

    fn read(&self, reader: &mut dyn Read, encoding: &str) -> anyhow::Result<Table> {
        let mut table = Table::new();

        // Convert to UTF-8 if needed
        let mut buffer = Vec::new();
        reader.read_to_end(&mut buffer)
            .context("Failed to read Sogou TSV data")?;

        let content = if encoding.eq_ignore_ascii_case("utf-8") {
            String::from_utf8(buffer)
                .context("Sogou TSV data is not valid UTF-8")?
        } else {
            convert_to_utf8(&buffer, encoding)
                .context("Failed to convert Sogou TSV encoding")?
        };

        // Parse TSV line by line
        for (line_num, line_content) in content.lines().enumerate() {
            let line = line_content.trim();

            // Skip empty lines and comments
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            // Split by tab
            let parts: Vec<&str> = line.split('\t').collect();

            if parts.len() < 2 {
                return Err(anyhow::anyhow!(
                    "Invalid Sogou TSV format at line {}: expected 2 columns, found {}",
                    line_num + 1,
                    parts.len()
                ));
            }

            let value = parts[0].to_string();
            let code = parts[1].to_string();

            // Validate entry
            let entry = Entry::new(value, None)
                .with_context(|| format!("Invalid entry at line {}", line_num + 1))?;

            table.entry(code).or_default().push(entry);
        }

        Ok(table)
    }

    fn write(&self, table: &Table, writer: &mut dyn Write, _encoding: &str) -> anyhow::Result<()> {
        use crate::core::merge::{render_entries, flatten_entries};

        // Write each code-value pair as a TSV line
        for (code, entries) in table.iter() {
            // Sort entries by weight (render) - Sogou format doesn't support weights
            let mut sorted_entries = entries.clone();
            render_entries(&mut sorted_entries);

            // Flatten entries for TSV output - Sogou format doesn't support multiple values
            let flattened = flatten_entries(&sorted_entries);

            // Write each flattened entry as a 2-column TSV line: value\tcode
            for (value, _weight) in flattened {
                writeln!(writer, "{}\t{}", value, code)
                    .context("Failed to write Sogou TSV line")?;
            }
        }

        Ok(())
    }
}
