# Quickstart Guide: Input Method Code Table Converter

**Feature**: 001-input-method-converter
**Date**: 2026-01-15

## Overview

This guide provides quick reference examples for using the `dconv` tool to convert and merge input method code tables. The tool operates as a Unix-style CLI with pipelining support for workflow composition.

## Installation

```bash
# Build from source
cargo build --release

# Binary will be at: target/release/dconv
```

## Important: File Redirection Not Supported

**⚠️ WARNING**: Do NOT use shell redirection operators (`>`, `>>`) with dconv.

### Why Redirection Fails

dconv writes **binary serialized data** to stdout, not human-readable text. Redirecting this output creates unreadable binary files.

### ✅ Correct: Use Piping

```bash
# Pipe between dconv invocations
dconv -f sogou input.txt | dconv -o output.txt -f rime
```

### ❌ Incorrect: File Redirection

```bash
# DO NOT DO THIS - creates unreadable binary file
dconv -f sogou input.txt > intermediate.bin

# DO NOT DO THIS - corrupts binary stream
dconv -f sogou input.txt >> data.bin
```

### How to Save Output

**For formatted/human-readable output**: Always use the `-o` flag:
```bash
dconv -f sogou input.txt | dconv -o readable_output.yaml
# readable_output.yaml contains YAML text
```

**For chaining multiple operations**: Use pipes (`|`):
```bash
dconv file1.txt | dconv file2.txt | dconv -o final_output.txt
```

All examples in this guide use correct piping patterns. Never redirect dconv stdout to a file.

## Basic Usage

### Convert Sogou to Default Format

Convert a Sogou cell dictionary to YAML format:

```bash
dconv -f sogou sogou_dict.txt | dconv -o output.yaml
```

### Convert Rime to Default Format

Convert a Rime dictionary to YAML format:

```bash
dconv -f rime rime_dict.txt | dconv -o output.yaml
```

### Convert Default to Rime

Convert YAML format back to Rime TSV:

```bash
dconv input.yaml | dconv -o rime_dict.txt -f rime
```

## Merging Dictionaries

### Merge Two Sogou Files

Combine multiple Sogou dictionaries:

```bash
dconv sogou1.txt | dconv sogou2.txt | dconv -o merged.txt
```

### Merge Different Formats

Combine Sogou and Rime dictionaries:

```bash
dconv -f sogou sogou.txt | dconv -f rime rime.txt | dconv -o merged.yaml
```

### Merge with Deduplication

When merging, duplicate values are deduplicated by weight (highest weight wins):

```bash
# file1.txt has: "zhong" -> "中" (weight: 100)
# file2.txt has: "zhong" -> "中" (weight: 200)
# Result: "zhong" -> "中" (weight: 200) - keeps highest weight

dconv file1.txt | dconv file2.txt | dconv -o merged.txt
```

## Encoding Handling

### Auto-Detect Encoding (Input Mode)

```bash
# Automatically detects GBK, UTF-8, etc.
dconv gbk_file.txt | dconv -o output.yaml
```

### Specify Input Encoding

```bash
# Force GBK encoding detection
dconv -e gbk gbk_file.txt | dconv -o output.yaml
```

### Specify Output Encoding

```bash
# Convert to GBK output
dconv input.txt | dconv -o gbk_output.txt -e gbk
```

### Convert Between Encodings

```bash
# Read GBK, output UTF-8
dconv -e gbk gbk_file.txt | dconv -o utf8_file.txt -e utf-8
```

## Format-Specific Features

### Default Format (YAML)

**Features**: Supports weights and multiple values per code

**Input example** (sogou_dict.txt):
```tsv
中	zhong
国	zhong
```

**Convert**:
```bash
dconv -f sogou sogou_dict.txt | dconv -o output.yaml
```

**Output** (output.yaml):
```yaml
zhong:
  - 中
  - 国
```

### Rime Format

**Features**: Supports weights, no multiple values (flattens multi-value entries)

**Input** (yaml_with_weights.yaml):
```yaml
zhong:
  - !weight 100 中
  - !weight 50 忠
  - 终
```

**Convert**:
```bash
dconv yaml_with_weights.yaml | dconv -o rime_dict.txt -f rime
```

**Output** (rime_dict.txt):
```tsv
中	zhong	100
忠	zhong	50
终	zhong
```

**Note**: Entries are sorted by weight (highest first), unweighted entries last.

### Sogou Format

**Features**: No weights, no multiple values (duplicates preserved per code)

**Input** (sogou_dict.txt):
```tsv
中	zhong
国	zhong
```

**Convert**:
```bash
dconv -f sogou sogou_dict.txt | dconv -o output.yaml
```

**Output** (output.yaml):
```yaml
zhong:
  - 中
  - 国
```

## Common Workflows

### Workflow 1: Convert Sogou to Rime

Convert Sogou dictionary for use in Rime input method:

```bash
dconv -f sogou sogou_dict.txt | dconv -o rime_dict.txt -f rime
```

### Workflow 2: Merge Multiple Rime Dictionaries

Combine multiple Rime dictionaries with deduplication:

```bash
dconv -f rime rime1.txt | \
dconv -f rime rime2.txt | \
dconv -f rime rime3.txt | \
dconv -o merged.txt -f rime
```

### Workflow 3: Extract High-Frequency Words

Filter by keeping only high-weight entries (post-processing step):

```bash
# Convert to YAML for easy editing
dconv -f rime rime_dict.txt | dconv -o temp.yaml

# Manually edit temp.yaml to remove low-weight entries

# Convert back to Rime
dconv temp.yaml | dconv -o filtered.txt -f rime
```

### Workflow 4: Batch Convert Multiple Files

Convert all Sogou files in a directory to Rime:

```bash
for file in *.txt; do
  dconv -f sogou "$file" | dconv -o "rime_$file" -f rime
done
```

### Workflow 5: Validate Dictionary Integrity

Check for encoding issues:

```bash
# Convert to default format to validate
dconv -f sogou suspect_file.txt | dconv -o test.yaml

# If no errors, file is valid
# Check test.yaml for expected content
```

## Error Handling

### File Not Found

```bash
$ dconv nonexistent.txt
Error: File not found: 'nonexistent.txt'
# Exit code: 1
```

### Invalid Encoding

```bash
$ dconv -e invalid-enc file.txt
Error: Unsupported encoding: 'invalid-enc'
# Exit code: 1
```

### Parse Error

```bash
$ dconv malformed.txt
Error: Failed to parse line 42: invalid TSV format
# Exit code: 1
```

### Missing Arguments

```bash
$ dconv
Error: At least one input file required
# Exit code: 1
```

## Performance Tips

### Large Files

For dictionaries with 10,000+ entries:

```bash
# Use explicit encoding to avoid detection overhead
dconv -e utf-8 large_file.txt | dconv -o output.yaml
```

### Batch Processing

Process multiple files efficiently by piping:

```bash
# Good: Single pipeline
dconv file1.txt | dconv file2.txt | dconv file3.txt | dconv -o merged.txt

# Avoid: Multiple separate invocations
dconv file1.txt -o temp1.txt
dconv file2.txt -o temp2.txt
dconv file3.txt -o temp3.txt
# Then merge temps (inefficient)
```

### Memory Usage

Tool uses memory proportional to unique code-value pairs:

- 10,000 entries: ~1 MB RAM
- 100,000 entries: ~10 MB RAM

## Troubleshooting

### Issue: "Failed to parse line"

**Cause**: Malformed TSV or YAML

**Solution**: Check line number for format violations:
- TSV: Must have correct column count (2 for Sogou, 2-3 for Rime)
- YAML: Check for syntax errors (indentation, quotes)

### Issue: Wrong characters in output

**Cause**: Incorrect encoding specified

**Solution**: Use correct encoding or let tool auto-detect:
```bash
# Try auto-detect first
dconv file.txt | dconv -o output.txt

# Specify if auto-detect fails
dconv -e gbk file.txt | dconv -o output.txt
```

### Issue: Duplicate entries in output

**Cause**: Expected behavior for formats without multi-value support

**Solution**: This is normal for Sogou/Rime formats which flatten multiple values. Use YAML format to see all values grouped by code.

## Advanced Examples

### Chain Multiple Format Conversions

```bash
# Sogou -> YAML -> Rime
dconv -f sogou sogou.txt | \
dconv -o intermediate.yaml | \
dconv intermediate.yaml | \
dconv -o final_rime.txt -f rime
```

### Create Weighted Dictionary from Unweighted Sources

```bash
# Start with unweighted Sogou dictionary
dconv -f sogou unweighted.txt | dconv -o temp.yaml

# Edit temp.yaml to add weights manually
# Example: add !weight 100 to high-frequency entries

# Convert to Rime with weights preserved
dconv temp.yaml | dconv -o weighted.txt -f rime
```

### Extract Unique Codes

```bash
# Convert to YAML to see all codes
dconv -f sogou mixed.txt | dconv -o all_codes.yaml

# Edit all_codes.yaml to remove unwanted codes

# Convert back
dconv all_codes.yaml | dconv -o filtered.txt -f sogou
```

## Getting Help

```bash
# Show help
dconv --help

# Show version
dconv --version
```

## See Also

- **CLI Contract**: [contracts/cli-commands.md](contracts/cli-commands.md) - Full CLI specification
- **Data Model**: [data-model.md](data-model.md) - Internal data structures
- **Research**: [research.md](research.md) - Technical decisions and rationale
