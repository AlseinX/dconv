// Rime TSV format implementation

use crate::core::{Entry, Table};
use crate::encoding::convert_to_utf8;
use crate::format::Format;
use anyhow::Context;
use std::io::{Read, Write};

/// Rime TSV format handler
///
/// Format: TSV with 2-3 columns (value, code, weight)
/// - Column 1: Value (the character/word to output)
/// - Column 2: Code (the input sequence)
/// - Column 3: Optional weight (higher = appears first)
/// - Weights supported
/// - No multiple values supported
pub struct RimeFormat;

impl Format for RimeFormat {
    fn name(&self) -> &str {
        "rime"
    }

    fn read(&self, reader: &mut dyn Read, encoding: &str) -> anyhow::Result<Table> {
        let mut table = Table::new();

        // Convert to UTF-8 if needed
        let mut buffer = Vec::new();
        reader.read_to_end(&mut buffer)
            .context("Failed to read Rime TSV data")?;

        let content = if encoding.eq_ignore_ascii_case("utf-8") {
            String::from_utf8(buffer)
                .context("Rime TSV data is not valid UTF-8")?
        } else {
            convert_to_utf8(&buffer, encoding)
                .context("Failed to convert Rime TSV encoding")?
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
                    "Invalid Rime TSV format at line {}: expected at least 2 columns, found {}",
                    line_num + 1,
                    parts.len()
                ));
            }

            let value = parts[0].to_string();
            let code = parts[1].to_string();

            // Parse optional weight column
            let weight = if parts.len() >= 3 {
                Some(parts[2].parse::<u64>()
                    .with_context(|| format!("Invalid weight at line {}: '{}'", line_num + 1, parts[2]))?)
            } else {
                None
            };

            // Validate entry
            let entry = Entry::new(value, weight)
                .with_context(|| format!("Invalid entry at line {}", line_num + 1))?;

            table.entry(code).or_default().push(entry);
        }

        Ok(table)
    }

    fn write(&self, table: &Table, writer: &mut dyn Write, _encoding: &str) -> anyhow::Result<()> {
        use crate::core::merge::{render_entries, flatten_entries};

        // Write each code-value pair as a TSV line
        for (code, entries) in table.iter() {
            // Sort entries by weight (render)
            let mut sorted_entries = entries.clone();
            render_entries(&mut sorted_entries);

            // Flatten entries for TSV output
            let flattened = flatten_entries(&sorted_entries);

            // Write each flattened entry as a line
            for (value, weight) in flattened {
                if let Some(w) = weight {
                    writeln!(writer, "{}\t{}\t{}", value, code, w)
                        .context("Failed to write Rime TSV line")?;
                } else {
                    writeln!(writer, "{}\t{}", value, code)
                        .context("Failed to write Rime TSV line")?;
                }
            }
        }

        Ok(())
    }
}
