// Entry type definition

use serde::{Deserialize, Serialize};

/// Represents a single value with optional weight for a given code
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Entry {
    /// The output text for this entry (e.g., "中", "国", "hello")
    pub value: String,
    /// Optional priority/frequency indicator (higher = appears first)
    pub weight: Option<u64>,
}

impl Entry {
    /// Create a new Entry with validation
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - value is empty
    /// - value contains a newline character
    pub fn new(value: String, weight: Option<u64>) -> anyhow::Result<Self> {
        if value.is_empty() {
            return Err(anyhow::anyhow!("Entry value cannot be empty"));
        }
        if value.contains('\n') {
            return Err(anyhow::anyhow!("Entry value cannot contain newline"));
        }

        Ok(Self { value, weight })
    }
}
