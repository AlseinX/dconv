// In-memory table structure

use crate::core::Entry;
use hashbrown::HashMap;

/// In-memory table mapping codes to sequences of entries
///
/// Uses hashbrown::HashMap for performance with large dictionaries
pub type Table = HashMap<String, Vec<Entry>>;

/// Serialize table to bincode format for stdin/stdout passing
pub fn serialize_table(table: &Table) -> anyhow::Result<Vec<u8>> {
    bincode::serialize(table).map_err(|e| anyhow::anyhow!("Failed to serialize table: {}", e))
}
