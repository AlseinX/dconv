// Format registry and tag definitions

use std::fmt;

/// Enum identifying supported file formats for runtime dispatch
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormatTag {
    /// YAML format with weights and multi-value support
    Default,
    /// Sogou TSV format: 2 cols, no weights, no multi-value
    Sogou,
    /// Rime TSV format: 2-3 cols, weights, no multi-value
    Rime,
}

impl std::str::FromStr for FormatTag {
    type Err = anyhow::Error;

    /// Parse format string (case-insensitive)
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "default" => Ok(FormatTag::Default),
            "sogou" => Ok(FormatTag::Sogou),
            "rime" => Ok(FormatTag::Rime),
            _ => Err(anyhow::anyhow!("Unknown format: '{}'", s)),
        }
    }
}

impl fmt::Display for FormatTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormatTag::Default => write!(f, "default"),
            FormatTag::Sogou => write!(f, "sogou"),
            FormatTag::Rime => write!(f, "rime"),
        }
    }
}

// Format trait will be defined in mod.rs
use crate::core::Table;

/// Dynamic dispatch interface for format implementations
pub trait Format: Send + Sync {
    /// Returns the format name for error messages
    fn name(&self) -> &str;

    /// Read from reader with specified encoding, populate table
    fn read(&self, reader: &mut dyn std::io::Read, encoding: &str) -> anyhow::Result<Table>;

    /// Write table to writer with specified encoding
    fn write(&self, table: &Table, writer: &mut dyn std::io::Write, encoding: &str) -> anyhow::Result<()>;
}

/// Format registry factory
pub struct FormatRegistry {
    formats: hashbrown::HashMap<FormatTag, Box<dyn Format>>,
}

impl FormatRegistry {
    /// Create new registry with all format implementations
    pub fn new() -> Self {
        let mut formats: hashbrown::HashMap<FormatTag, Box<dyn Format>> = hashbrown::HashMap::new();

        // Register all available formats
        formats.insert(FormatTag::Default, Box::new(crate::format::default::DefaultFormat));
        formats.insert(FormatTag::Sogou, Box::new(crate::format::sogou::SogouFormat));
        formats.insert(FormatTag::Rime, Box::new(crate::format::rime::RimeFormat));

        Self { formats }
    }

    /// Get format implementation by tag
    pub fn get(&self, tag: &FormatTag) -> Option<&dyn Format> {
        self.formats.get(tag).map(|b| b.as_ref())
    }

    /// Parse format string and retrieve format
    pub fn from_str(&self, s: &str) -> anyhow::Result<&dyn Format> {
        let tag = s.parse::<FormatTag>()?;
        self.get(&tag)
            .ok_or_else(|| anyhow::anyhow!("Format '{}' not registered", tag))
    }
}

impl Default for FormatRegistry {
    fn default() -> Self {
        Self::new()
    }
}
