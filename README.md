# dconv - Unix-style Input Method Code Table Converter

A command-line tool for converting and merging input method dictionary files between different formats (Sogou, Rime, YAML).

## Features

- **Format Support**: Sogou TSV, Rime TSV, Default YAML
- **Bidirectional Conversion**: Convert between any supported formats
- **Weight Preservation**: Maintains entry weight/priority information
- **Workflow Automation**: Unix-style piping for chaining operations
- **Encoding Detection**: Automatic encoding detection with explicit error handling
- **Merge & Deduplicate**: Combine multiple dictionaries with intelligent deduplication

## Installation

### From Source

```bash
# Clone the repository
git clone <repository-url>
cd dconv

# Build release binary
cargo build --release

# The binary will be at: target/release/dconv
```

### System-wide Installation

```bash
# Install to /usr/local/bin
sudo cp target/release/dconv /usr/local/bin/

# Or add to PATH
export PATH="$PATH:$PWD/target/release"
```

## Quick Start

### Convert Sogou to YAML

```bash
# Convert a Sogou TSV file to default YAML format
dconv -f sogou input.txt | dconv -o output.yaml
```

### Convert Rime to YAML

```bash
# Convert a Rime TSV file to YAML, preserving weights
dconv -f rime input.txt | dconv -o output.yaml
```

### Merge Multiple Dictionaries

```bash
# Merge two Sogou files into one YAML file
dconv -f sogou file1.txt | dconv -f sogou file2.txt | dconv -o merged.yaml
```

## Usage

### Basic Syntax

```bash
dconv [OPTIONS] [FILES]...
```

### Modes

#### Input Mode (default)

Reads one or more files, converts them to in-memory table format, and writes serialized table to stdout.

```bash
dconv -f sogou input.txt > table.bin
```

#### Output Mode (`-o` flag)

Reads serialized table from stdin and writes formatted output to file.

```bash
dconv -o output.yaml < table.bin
```

### Piping Workflows

The tool supports Unix-style piping for workflow composition:

```bash
# Convert Sogou to YAML
dconv -f sogou input.txt | dconv -o output.yaml

# Convert Rime to YAML
dconv -f rime input.txt | dconv -o output.yaml

# Merge multiple files
dconv -f sogou file1.txt | dconv -f sogou file2.txt | dconv -o merged.yaml

# Convert YAML back to Rime
dconv -f default input.yaml | dconv -o output.txt
```

⚠️ **Important**: Do not use shell redirection (`>`, `>>`) on stdout, as it contains binary serialized data. Always use piping (`|`) or the `-o` flag for output files.

### Options

| Option | Short | Description |
|--------|-------|-------------|
| `--format <FORMAT>` | `-f` | Specify format: `sogou`, `rime`, or `default` (YAML) |
| `--output` | `-o` | Enable output mode (write formatted output to file) |
| `--encoding <ENCODING>` | `-e` | Override encoding detection (e.g., `utf-8`, `gbk`, `big5`) |
| `--help` | `-h` | Display help information |
| `--version` | `-V` | Display version information |

### Supported Formats

#### Sogou Format

- **Type**: TSV (Tab-Separated Values)
- **Columns**: value, code (2 columns)
- **Weights**: Not supported
- **Multiple Values**: Not supported
- **Example**:
  ```
  你好	zhong
  好	hao
  ```

#### Rime Format

- **Type**: TSV (Tab-Separated Values)
- **Columns**: value, code, weight (2-3 columns)
- **Weights**: Supported (optional third column)
- **Multiple Values**: Not supported
- **Example**:
  ```
  中	zhong	100
  中国	zhongguo	50
  ```

#### Default Format (YAML)

- **Type**: YAML
- **Weights**: Supported (as YAML tags)
- **Multiple Values**: Supported (as arrays)
- **Example**:
  ```yaml
  zhong:
    - 中
    !100
    - 中国
    !50
  hao:
    - 好
  ```

## Examples

### Example 1: Simple Format Conversion

Convert a Sogou dictionary to YAML:

```bash
# Create test file
cat > sogou.txt << EOF
你好	zhong
好	hao
中国	zhongguo
EOF

# Convert to YAML
dconv -f sogou sogou.txt | dconv -o output.yaml

# View output
cat output.yaml
```

Output:
```yaml
zhong:
  - 你好
hao:
  - 好
zhongguo:
  - 中国
```

### Example 2: Rime with Weights

Convert Rime TSV to YAML while preserving weights:

```bash
# Create Rime format file
cat > rime.txt << EOF
中	zhong	100
中国	zhongguo	50
忠	zhong	75
EOF

# Convert to YAML
dconv -f rime rime.txt | dconv -o output.yaml
```

### Example 3: Merge Dictionaries

Merge multiple Sogou files:

```bash
# File 1
cat > file1.txt << EOF
苹果	pingguo
橙子	chengzi
EOF

# File 2
cat > file2.txt << EOF
香蕉	xiangjiao
葡萄	putao
EOF

# Merge both files
dconv -f sogou file1.txt | dconv -f sogou file2.txt | dconv -o merged.yaml
```

### Example 4: Bidirectional Conversion

Convert from YAML back to Rime format:

```bash
# Create YAML input
cat > input.yaml << EOF
zhong:
  - 中
  !100
pingguo:
  - 苹果
EOF

# Convert to Rime TSV
dconv -f default input.yaml | dconv -o output.txt
```

### Example 5: Handling Encoding

Specify encoding explicitly if auto-detection fails:

```bash
# Convert GBK-encoded file
dconv -f sogou -e gbk input.txt | dconv -o output.yaml
```

## Behavior

### Merging & Deduplication

When merging data from multiple sources:

- **Same code, same value**: Keeps the entry with highest weight
- **Same code, same value, equal weight**: Keeps the one that appears first
- **Different codes**: All entries preserved

### Weight-Based Sorting

For formats that don't support weights (Sogou, Rime output):
- Entries are sorted by weight (highest first)
- Unweighted entries appear last
- Original order preserved for equal weights

### Flattening

For formats that don't support multiple values (Sogou, Rime):
- Multiple values for a code are flattened into separate lines
- Each value-code pair becomes a separate TSV row

## Error Handling

The tool provides clear error messages for common issues:

```bash
# Missing file
dconv nonexistent.txt
# Error: Failed to open file 'nonexistent.txt'

# Invalid encoding
dconv -f sogou invalid.txt
# Error: Unable to detect encoding. Specify encoding explicitly with -e flag

# Invalid format
dconv -f unknown input.txt
# Error: Unknown format: 'unknown'. Valid formats: sogou, rime, default
```

All errors are written to stderr, and the tool exits with non-zero status on failure.

## Performance

- **Small files** (< 10,000 entries): < 1 second
- **Medium files** (10,000-50,000 entries): < 5 seconds
- **Memory usage**: Proportional to in-memory table size
- **Piping overhead**: Minimal (binary serialization)

## Testing

Run the test suite:

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_sogou_to_default_conversion
```

## Project Structure

```
dconv/
├── src/
│   ├── main.rs          # Binary entry point
│   ├── cli/             # CLI argument parsing and orchestration
│   ├── core/            # Core data structures (Table, Entry, merge logic)
│   ├── format/          # Format handlers (Sogou, Rime, Default)
│   └── encoding/        # Encoding detection and conversion
├── tests/
│   └── workflow_tests.rs # Integration tests
├── Cargo.toml
└── README.md
```

## Constitution

This project follows a strict constitution with 11 principles covering:
- Explicit behavior requirements
- Performance consciousness
- Standard library preference
- Rust alignment and idiomatic patterns
- Memory safety (no unsafe code)
- Code organization
- Binary-only target (no library)

See `.specify/memory/constitution.md` for complete governance.

## License

[Specify your license here]

## Contributing

[Specify contribution guidelines here]

## Version History

- **0.1.0** (2026-01-16): Initial release
  - Sogou, Rime, and YAML format support
  - Bidirectional conversion
  - Piping workflow support
  - Weight preservation and deduplication
  - Comprehensive test coverage (14 tests)
