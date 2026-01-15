// CLI argument parsing with clap

use clap::Parser;
use crate::format::FormatTag;

/// Unix-style input method code table converter
///
/// Reads input method dictionary files and converts between formats.
/// Supports pipelining for workflow automation.
#[derive(Parser, Debug)]
#[command(name = "dconv")]
#[command(about = "Convert input method code tables between formats", long_about = None)]
pub struct Args {
    /// Format specification (sogou, rime, default/yaml)
    ///
    /// Required for both input and output modes.
    #[arg(short = 'f', long, value_name = "FORMAT")]
    pub format: Option<String>,

    /// Enable output mode
    ///
    /// When set, reads serialized table from stdin and writes formatted output to OUTPUT_FILE.
    /// Serialized table is also written to stdout for pipelining.
    #[arg(short = 'o', long, action = clap::ArgAction::SetTrue)]
    pub output: bool,

    /// Character encoding (e.g., utf-8, gbk, big5)
    ///
    /// Override encoding detection. Defaults to auto-detection.
    #[arg(short = 'e', long, value_name = "ENCODING")]
    pub encoding: Option<String>,

    /// Input file(s) (input mode) or output file (output mode)
    ///
    /// Input mode: one or more input file paths
    /// Output mode: exactly one output file path
    #[arg(value_name = "FILES")]
    pub files: Vec<String>,
}

impl Args {
    /// Validate arguments for the selected mode
    pub fn validate(&self) -> anyhow::Result<()> {
        // Format is always required
        if self.format.is_none() {
            return Err(anyhow::anyhow!(
                "Must specify --format (-f) flag"
            ));
        }

        // Validate format name
        if let Some(ref format) = self.format {
            format.parse::<FormatTag>()?;
        }

        // Validate file arguments based on mode
        if !self.output {
            // Input mode
            if self.files.is_empty() {
                return Err(anyhow::anyhow!(
                    "Input mode requires at least one input file"
                ));
            }
        } else {
            // Output mode
            if self.files.len() != 1 {
                return Err(anyhow::anyhow!(
                    "Output mode requires exactly one output file, got {}",
                    self.files.len()
                ));
            }
        }

        Ok(())
    }

    /// Get the format tag (convenience method)
    pub fn get_format(&self) -> anyhow::Result<FormatTag> {
        match &self.format {
            Some(f) => f.parse::<FormatTag>(),
            None => Err(anyhow::anyhow!("Format not specified")),
        }
    }
}
