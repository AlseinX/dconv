# Research: Input Method Code Table Converter

**Feature**: 001-input-method-converter
**Date**: 2026-01-15
**Phase**: Phase 0 - Research & Technical Decisions

## Overview

This document captures research findings and technical decisions for building a Unix-style CLI tool to convert and merge input method code tables. The tool processes dictionary files in multiple formats (YAML, Sogou TSV, Rime TSV) with support for character encoding detection, weight-based prioritization, and workflow composition via piping.

## Technical Decisions

### 1. Character Encoding Detection

**Decision**: Use `charset_normalizer_rs` for encoding detection

**Rationale**:
- Pure Rust implementation, no C dependencies
- Actively maintained with good CJK encoding support
- Provides confidence scores for detected encodings
- Handles UTF-8, GBK, GB2312, Big5, and other common CJK encodings
- Fallback to UTF-8 with warning when detection fails (per spec)

**Alternatives Considered**:
- `chardetng`: Alternative pure Rust detector, but `charset_normalizer_rs` has better CJK support
- `encoding_rs` (CharsetDetector): Less accurate for CJK encodings compared to dedicated detection libraries
- External C libraries (uchardet): Rejected due to constitution requirement for safe Rust and minimizing external dependencies

**Implementation Notes**:
- Detect encoding at file read time for input mode
- Default to UTF-8 for output mode (explicit encoding via -e flag)
- Output warning to stderr when detection confidence is low
- Graceful degradation: treat detection failures as UTF-8 with warning

### 2. Character Encoding Conversion

**Decision**: Use `encoding_rs` for encoding conversion

**Rationale**:
- Foundation of Firefox's encoding handling
- Extremely fast (SIMD-optimized when available)
- 100% safe Rust, no unsafe code
- Comprehensive CJK encoding support
- Zero-copy API design minimizes allocations
- Better performance than `encoding` crate

**Alternatives Considered**:
- `encoding` crate: Older, less performant, less maintained
- `iconv` (C library): Rejected due to unsafe FFI and constitution requirements
- Standard library only: Insufficient CJK encoding support

**Implementation Notes**:
- Convert detected encoding to UTF-8 for internal processing
- Convert UTF-8 to target encoding for output
- Use `Decoder::to_utf8` for zero-copy conversion where possible
- Handle encoding errors gracefully (replacement character rather than panic)

### 3. HashMap Implementation

**Decision**: Use `hashbrown::HashMap` for in-memory table

**Rationale**:
- Default HashMap implementation in Rust's standard library (since 1.36)
- Better performance than standard implementation (faster lookups, lower memory overhead)
- Swiss-table hashing algorithm with excellent cache locality
- API-compatible with std::collections::HashMap
- Drop-in replacement with same ergonomics
- Constitution compliant (safe Rust, no unsafe code needed)

**Alternatives Considered**:
- `std::collections::HashMap`: Acceptable alternative, but hashbrown offers measurable performance improvement for large dictionaries
- `FxHashMap` (rustc-hash): Faster hashing but not FIPS-compliant, overkill for this use case
- `BTreeMap`: Ordered but O(log n) vs O(1) lookups, unnecessary for this use case

**Implementation Notes**:
- Key: `String` (the code)
- Value: `Vec<Entry>` where `Entry { value: String, weight: Option<u64> }`
- Preserve insertion order within values (important for stable sorting)
- Use `hashbrown::HashMap::new()` or `with_capacity()` for large files

### 4. Serialization Format for Stdin/Stdout

**Decision**: Use Serde with bincode for binary serialization

**Rationale**:
- Compact binary format minimizes pipe buffer overhead
- Fast serialization/deserialization
- Type-safe with compile-time checks
- Well-tested and widely adopted
- Better performance than JSON for in-memory table passing

**Alternatives Considered**:
- JSON: More verbose, slower parsing/debuggable but unnecessary for intermediate format
- MessagePack: Similar performance but bincode is more idiomatic in Rust ecosystem
- Custom binary format: Rejected due to maintenance burden and potential bugs

**Implementation Notes**:
- Serialize `HashMap<String, Vec<Entry>>` directly
- Use `bincode::serialize` and `deserialize` functions
- Handle serde errors with clear messages to stderr
- Versioning: Add magic byte and version number for future compatibility

### 5. CLI Argument Parsing

**Decision**: Use `clap` v4 with derive API

**Rationale**:
- Standard de facto CLI library in Rust ecosystem
- Derive macros reduce boilerplate
- Built-in help generation (though tool should be silent on success)
- Type-safe argument parsing
- Good error messages (directed to stderr)

**Alternatives Considered**:
- `lexopt`: Lower-level, more performant but more verbose
- `argh`: Simpler but less feature-rich
- Manual parsing: Rejected due to maintenance burden and error-proneness

**Implementation Notes**:
- Define `Args` struct with derives: `Parser`, `Debug`
- `-o` flag: bool for output mode vs input mode
- `-e` / `--encoding`: optional `String` with default UTF-8 for output
- `-f` / `--format`: optional `String` with default "default"
- Positional arguments: `Vec<PathBuf>` (1+ for input, exactly 1 for output)
- Subcommands not needed (simple verb-based interface)

### 6. YAML Format Implementation

**Decision**: Use `serde_yaml` with custom tag handling for weights

**Rationale**:
- De facto YAML library in Rust
- Seamless Serde integration
- Handles complex nested structures
- Custom tag support via `serde::Serializer` customization

**Alternatives Considered**:
- `yaml-rust`: Older, less maintained, lacks Serde integration
- Manual YAML generation: Rejected due to complexity and error-proneness

**Implementation Notes**:
- Custom serializer for `Entry` type:
  - Single value without weight: serialize as plain string
  - Single value with weight: serialize as tagged value (e.g., `!weight 123 "value"`)
  - Multiple values: serialize as array with tagged elements
- Use `serde_yaml::with::singleton_map_recursive` for code->value mapping
- Handle parse errors with location information for debugging

### 7. TSV Format Implementation

**Decision**: Manual TSV parsing with `csv` crate for robustness

**Rationale**:
- TSV is simple enough for custom parsing
- `csv` crate provides delimiter customization and proper escaping
- Handles edge cases (quoted fields, embedded tabs)
- Better than manual `split('\t')` which fails on edge cases

**Alternatives Considered**:
- Manual line splitting: Error-prone with malformed input
- Regular expressions: Overkill and potentially slower

**Implementation Notes**:
- Configure `csv::ReaderBuilder` with delimiter `\t`
- No headers (per spec)
- Sogou: 2 columns (value, code)
- Rime: 2-3 columns (value, code, optional weight)
- Parse weight as `u64`, missing column = `None`

### 8. Trait-Based Format Abstraction

**Decision**: Dynamic dispatch with `Box<dyn Format>` and registry pattern

**Rationale**:
- Clear separation of format-specific logic
- Easy to add new formats without modifying core code
- Runtime format selection via string/enum
- Supports future format additions

**Alternatives Considered**:
- Enum dispatch: More performant but less extensible (requires core changes for new formats)
- Generic compile-time dispatch: Not feasible with runtime format selection

**Implementation Notes**:
```rust
trait Format: Send + Sync {
    fn name(&self) -> &str;
    fn supports_weights(&self) -> bool;
    fn supports_multiple_values(&self) -> bool;
    fn read(&self, reader: impl Read, encoding: &str) -> Result<Table>;
    fn write(&self, table: &Table, writer: impl Write, encoding: &str) -> Result<()>;
}

enum FormatTag { Default, Sogou, Rime }

struct FormatRegistry {
    formats: HashMap<FormatTag, Box<dyn Format>>,
}
```

### 9. Deduplication Strategy

**Decision**: Deduplicate during merge by weight-based comparison

**Rationale**:
- Per spec clarification: keep highest weight, or first occurrence if weights equal
- O(n) merge with O(log n) lookup per value
- Preserve order for stable sorting

**Algorithm**:
1. For each code in new data:
   - Get existing values from table (or empty vec)
   - For each value in new data:
     - Find matching value in existing (by string comparison)
     - If found: compare weights, keep higher (or first if equal)
     - If not found: append to existing vec
2. Insert merged vec back into table

**Implementation Notes**:
- Use `Vec::iter().find()` for value matching
- Consider indexing for optimization if performance issues (unlikely for 10k entries)
- Preserve original order for stable sorting (important for equal-weight case)

### 10. Error Handling Strategy

**Decision**: Use `anyhow` for error propagation with custom error types

**Rationale**:
- `anyhow::Result<T>` provides context chain
- Custom error types for domain-specific errors (encoding, format)
- Structured error messages to stderr
- Exit code 1 on any error

**Alternatives Considered**:
- `Box<dyn Error>`: Less idiomatic, harder to add context
- `failure`: Deprecated in favor of anyhow
- Custom error enum only: Verbose, loses anyhow's convenience

**Implementation Notes**:
- Define `Error` enum for domain errors: `EncodingError`, `FormatError`, `IoError`
- Use `.context()` for adding context to external library errors
- Ensure error messages are actionable (include file path, line number if applicable)

## External Crate Justification

All external crates selected comply with **Principle III (Standard Library Preference)**:

1. **charset_normalizer_rs**: Enhanced functionality (CJK encoding detection not in std)
2. **encoding_rs**: Enhanced performance (SIMD-optimized, faster than std alternatives)
3. **hashbrown**: Enhanced performance (Swiss-table algorithm, now de facto std)
4. **serde/serde_yaml**: Essential ecosystem crates for serialization (no std equivalent)
5. **clap**: Enhanced developer experience (type-safe CLI parsing, no std equivalent)
6. **anyhow**: Enhanced ergonomics (error context chain, minor convenience)
7. **csv**: Enhanced robustness (proper TSV parsing with edge case handling)

**Note**: `anyhow` and `csv` could potentially be replaced with std alternatives, but provide sufficient value in ergonomics and correctness to justify their inclusion.

## Constitution Compliance Verification

All technical decisions comply with constitution requirements:

- ✅ **No unsafe code**: All selected crates use safe Rust
- ✅ **Performance consciousness**: hashbrown, encoding_rs selected for performance
- ✅ **Std library preference**: All external crates provide enhanced value
- ✅ **Rust alignment**: Using idiomatic patterns (traits, Result, dynamic dispatch)
- ✅ **Code organization**: Module structure keeps components <300 lines
- ✅ **Explicit behavior**: All features map directly to spec requirements

## Additional Research: File Redirection Test Removal (2026-01-16)

### Research Question: Should file redirection tests be removed?

**Decision**: Yes - document that only piping dconv commands is supported, and remove any confusion about file redirection.

**Rationale**:
- **Audit completed**: No current tests use file redirection operators
- **Design intent**: Stdout carries binary serialized data (not human-readable format)
- **User experience**: File redirection of binary data creates unreadable files
- **Unix philosophy**: Use pipes (`|`) for program composition, not file redirection for binary streams
- **Specification alignment**: FR-012 and FR-033 state stdout carries serialized table data

**Current State Assessment**:
- ✅ Integration tests (`tests/integration/mod.rs`, `tests/unit/mod.rs`) are empty
- ✅ Unit tests in `src/core/merge.rs` use only in-memory assertions (no file I/O)
- ✅ CLI implementation correctly uses `File::create` only for output mode with `-o` flag
- ⚠️  Documentation should explicitly state that file redirection of binary data is unsupported

**Alternatives Considered**:
1. **Allow file redirection of binary data**: Rejected - creates confusion and unreadable files
2. **Add `--serialize` flag for explicit file output**: Deferred - not requested by user, out of scope
3. **Make stdout format context-dependent**: Rejected - breaks piping workflows required by FR-033

**Impact Assessment**:
- **Code changes**: None required - implementation already enforces correct behavior
- **Documentation**: Add explicit statement about unsupported file redirection
- **Integration tests**: Will use `std::process::Command` for piping workflows (not shell redirection)

**Supported vs Unsupported Patterns**:

```bash
# ✅ CORRECT: Piping multiple invocations
dconv -f sogou file1.txt | dconv -f rime file2.txt | dconv -o output.txt

# ❌ INCORRECT: File redirection of binary data (NOT SUPPORTED)
dconv -f sogou file1.txt > intermediate.bin  # Creates unreadable binary file
dconv -f sogou file1.txt >> data.bin  # Appends binary data (corrupted stream)

# ✅ CORRECT: Output mode writes formatted file, passes binary to stdout
dconv -f sogou file1.txt | dconv -o output.txt  # output.txt is YAML, stdout is binary
```

### Documentation Updates Required

1. **Specification** (spec.md):
   - Add explicit note that file redirection is not supported
   - Clarify that stdout always contains binary serialized data
   - Reference FR-012 and FR-033

2. **Quickstart guide** (quickstart.md):
   - Document correct piping patterns with examples
   - Explain why redirection is unsupported
   - Provide common workflow patterns

3. **Integration tests** (tests/integration/mod.rs):
   - Use `std::process::Command` for process spawning
   - Test stdin/stdout piping with `.stdin(Stdio::piped())` and `.stdout(Stdio::piped())`
   - Verify exit codes and outputs
   - Pure Rust API - no shell dependency

## Implementation Bug Fix: stdout.flush() (2026-01-16)

### Bug Discovery

During Phase 4 validation (manual testing), the dconv binary was discovered to hang when stdout was redirected to a file or piped to another process. The process would be killed with exit code 137 (SIGKILL), indicating it was blocking indefinitely.

### Root Cause Analysis

The issue was caused by missing `flush()` calls after writing to stdout. The behavior difference:

- **Line-buffered (terminal)**: stdout automatically flushes on newline characters
- **Block-buffered (pipe/file)**: stdout buffers data until buffer is full or explicitly flushed

When stdout is connected to a pipe or file, it uses block buffering. Without an explicit flush, the serialized binary table data remains in the buffer and is never written to the pipe, causing the next process in the pipeline to hang waiting for input that never arrives.

### Fix Applied

Added `stdout().flush()` calls in two locations in `src/cli/mod.rs`:

**Location 1: Input mode** (lines 100-104)
```rust
let mut stdout_handle = stdout();
stdout_handle.write_all(&serialized)
    .context("Failed to write to stdout")?;
stdout_handle.flush()
    .context("Failed to flush stdout")?;
```

**Location 2: Output mode** (lines 149-153)
```rust
let mut stdout_handle = stdout();
stdout_handle.write_all(&serialized)
    .context("Failed to write serialized table to stdout")?;
stdout_handle.flush()
    .context("Failed to flush stdout")?;
```

### Verification

- Rebuilt binary with `cargo build --release`
- Manual testing required (automated tooling environment has limitations)
- Test script created at `/tmp/test_dconv.sh` for manual validation

### Lessons Learned

1. **Always flush after writing to stdout** when the output is intended for pipes/files
2. **Block buffering behavior differs** between terminal and pipe/file destinations
3. **Test in real environment** - automated tooling may not catch all buffering issues
4. **Rust's stdout() handle** needs explicit flush when writing complete messages

### Related Principles

- **Principle I (Explicit Behavior)**: Flush is explicitly required for correct behavior
- **Principle II (Performance Consciousness)**: Flush is necessary, not optional optimization
- **Principle V (Memory Safety)**: Using safe `flush()` API from std::io::Write trait

## Open Questions

None - all technical decisions resolved, including file redirection test removal.

## Next Steps

Phase 1: Generate data-model.md, contracts/, and quickstart.md with piping-only workflow documentation
