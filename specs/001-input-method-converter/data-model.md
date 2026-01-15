# Data Model: Input Method Code Table Converter

**Feature**: 001-input-method-converter
**Date**: 2026-01-15
**Phase**: Phase 1 - Data Model & Entity Design

## Overview

This document defines the core data structures for the input method code table converter. The model centers around an in-memory table that accumulates code-value mappings across piped invocations, with support for weighted entries and format-specific rendering.

## Core Entities

### 1. Entry

**Purpose**: Represents a single value with optional weight for a given code.

**Fields**:
- `value: String` - The output text for this entry (e.g., "中", "国", "hello")
- `weight: Option<u64>` - Optional priority/frequency indicator (higher = appears first)

**Constraints**:
- `value` cannot be empty or contain newline characters (per spec assumptions)
- `weight` is non-negative when present (per spec assumptions)
- Unweighted entries treated as lowest priority during rendering

**Validation Rules**:
- Empty string values rejected with error
- Newline in values rejected with error (format corruption risk)
- Weight values must be non-negative

**Example**:
```rust
struct Entry {
    value: String,
    weight: Option<u64>,
}
```

### 2. Table

**Purpose**: In-memory hash map mapping codes to sequences of entries. Accumulates state across piped invocations.

**Type**:
```rust
type Table = HashMap<String, Vec<Entry>>;
// Using hashbrown::HashMap for performance
```

**Fields** (implicit in HashMap):
- **Key**: `String` - The input method code (e.g., "a", "zhong", "ni hao")
- **Value**: `Vec<Entry>` - Ordered sequence of entries for this code

**Constraints**:
- Codes are case-sensitive (preserving input format)
- Order within `Vec<Entry>` must be preserved (critical for stable sorting)
- Empty codes allowed (edge case for format compatibility)

**Behavior**:
- **Merging**: When reading from file, merge with stdin table by code
- **Deduplication**: Within each code, deduplicate `Entry.value` keeping highest weight (or first occurrence if weights equal)
- **Rendering**: Sort entries by weight before format-specific output
- **Flattening**: For formats without multi-value support, expand to multiple code-value pairs

**Example State**:
```yaml
"zhong": [
  Entry { value: "中", weight: Some(100) },
  Entry { value: "忠", weight: Some(50) },
  Entry { value: "终", weight: None },
],
"a": [
  Entry { value: "啊", weight: Some(200) },
]
```

### 3. FormatTag

**Purpose**: Enum identifying supported file formats for runtime dispatch.

**Variants**:
```rust
enum FormatTag {
    Default,  // YAML with weights and multi-value support
    Sogou,    // TSV, 2 cols, no weights, no multi-value
    Rime,     // TSV, 2-3 cols, weights, no multi-value
}
```

**Serialization**:
- String representation for CLI: `"default"`, `"sogou"`, `"rime"`
- Case-insensitive parsing from user input

### 4. Format Trait

**Purpose**: Dynamic dispatch interface for format implementations.

**Definition**:
```rust
trait Format: Send + Sync {
    /// Returns the format name for error messages
    fn name(&self) -> &str;

    /// Whether this format preserves weight information
    fn supports_weights(&self) -> bool;

    /// Whether this format supports multiple values per code
    fn supports_multiple_values(&self) -> bool;

    /// Read from reader with specified encoding, populate table
    fn read(
        &self,
        reader: impl Read,
        encoding: &str,
    ) -> Result<Table>;

    /// Write table to writer with specified encoding
    fn write(
        &self,
        table: &Table,
        writer: impl Write,
        encoding: &str,
    ) -> Result<()>;
}
```

**Implementations**:
- `DefaultFormat`: YAML-based, supports weights and multiple values
- `SogouFormat`: TSV-based, no weights, no multiple values
- `RimeFormat`: TSV-based, supports weights, no multiple values

### 5. FormatRegistry

**Purpose**: Factory for creating format instances by tag.

**Structure**:
```rust
struct FormatRegistry {
    formats: HashMap<FormatTag, Box<dyn Format>>,
}

impl FormatRegistry {
    fn new() -> Self;
    fn get(&self, tag: &FormatTag) -> Option<&dyn Format>;
    fn from_str(s: &str) -> Result<FormatTag>;
}
```

**Behavior**:
- Singleton pattern (global registry)
- Initialized with all format implementations at startup
- Returns error for unknown format tags

## Data Flow

### Input Operation (no `-o` flag)

```
1. Detect stdin is piped
   ├─ Yes: Deserialize Table from stdin (bincode format)
   └─ No:  Start with empty Table

2. For each input file:
   a. Detect encoding (charset_normalizer_rs)
   b. Convert to UTF-8 (encoding_rs)
   c. Parse file via Format::read()
   d. Merge into existing Table (deduplicate by value, keep highest weight)

3. Serialize Table to stdout (bincode format)
4. Exit code 0
```

### Output Operation (with `-o` flag)

```
1. Detect stdin is piped
   ├─ Yes: Deserialize Table from stdin (bincode format)
   └─ No:  Start with empty Table

2. Determine output format (from `-f` flag or default to "default")
3. Get Format implementation from registry
4. Detect/confirm output encoding (from `-e` flag or default to UTF-8)

5. Render Table:
   - For each code: sort entries by weight (highest first, unweighted last)
   - Preserve order for equal weights

6. Flatten if needed (based on format capabilities):
   - If format doesn't support multiple values: expand to multiple code-value pairs
   - If format doesn't support weights: omit weight from output

7. Write to file via Format::write()
8. Exit code 0
```

## State Transitions

### Table Lifecycle

```
Empty Table (initial)
    ↓
[Read File 1] → Partial Table
    ↓
[Read File 2] → Merged Table (with deduplication)
    ↓
[Read File 3] → Complete Table
    ↓
[Render] → Sorted Table (by weight)
    ↓
[Flatten] → Flattened Table (if needed)
    ↓
[Serialize] → Binary Output (to stdin or file)
```

### Entry State During Merge

```
Existing: [A(w:10), B(w:5), C(w:None)]
New:      [B(w:15), D(w:5), C(w:None)]

Merge Result:
- A(w:10)   → kept (not in new)
- B(w:15)   → replaces B(w:5) (higher weight)
- C(w:None) → kept (first occurrence, weights equal)
- D(w:5)    → appended (not in existing)

Result: [A(w:10), B(w:15), C(w:None), D(w:5)]
```

## Validation

### Entry Validation

```rust
impl Entry {
    fn new(value: String, weight: Option<u64>) -> Result<Self> {
        if value.is_empty() {
            return Err(Error::InvalidEntry("value cannot be empty".into()));
        }
        if value.contains('\n') {
            return Err(Error::InvalidEntry("value cannot contain newline".into()));
        }
        Ok(Self { value, weight })
    }
}
```

### Table Validation

- Implicit validation during merge (duplicate detection)
- No explicit validation on Table structure (HashMap guarantees uniqueness)
- Format validation happens during read/write (e.g., TSV column count)

## Performance Considerations

### Memory Layout

- **HashMap overhead**: ~8 bytes per entry + key/value storage
- **Entry size**: `String` (heap-allocated) + `Option<u64>` (8 bytes)
- **Estimated**: ~100 bytes per code-value pair for typical CJK entries
- **10k entries**: ~1 MB (well within acceptable range)

### Optimization Opportunities

1. **String interning**: If profiling shows excessive allocations, intern repeated codes
2. **Entry indexing**: If value lookup becomes bottleneck (unlikely for 10k entries)
3. **Chunked processing**: For very large files (>100k entries), process in chunks

### Compliance with Constitution

- ✅ **No unnecessary clones**: Use `&str` references where possible during parsing
- ✅ **Avoid intermediate collections**: Iterate directly over file lines
- ✅ **Prefer borrowing**: Pass `&Table` to format writers, not cloned copies
- ✅ **Zero unsafe code**: All data structures use safe Rust only

## Summary

The data model centers on a simple but powerful structure: `HashMap<String, Vec<Entry>>`. This design:

1. Supports efficient code-based lookup (O(1))
2. Preserves entry order for stable sorting
3. Enables straightforward merge and deduplication logic
4. Maps cleanly to both YAML and TSV formats
5. Maintains clear separation between data and presentation (format trait)

All structures are 100% safe Rust with no unsafe code, comply with performance requirements (sub-second for 10k entries), and support the full range of format-specific behaviors (weights, multi-value, flattening, rendering).
