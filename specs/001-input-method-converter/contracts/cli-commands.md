# CLI Contract: Input Method Code Table Converter

**Feature**: 001-input-method-converter
**Date**: 2026-01-15
**Type**: Command-Line Interface Contract

## Overview

This contract defines the command-line interface for the input method code table converter tool. The interface follows Unix conventions with stdin/stdout pipelining and verb-based operation modes.

## Command Structure

### Binary Name

`dconv` (short for "dictionary converter")

### Basic Syntax

```bash
dconv [OPTIONS] [FILES]...           # Input mode (read files)
dconv -o [OPTIONS] <OUTPUT>          # Output mode (write file)
```

## Operation Modes

### Input Mode (default)

**Purpose**: Read one or more dictionary files and merge into in-memory table.

**Invocation**:
```bash
dconv [OPTIONS] <FILE> [<FILE>...]
```

**Behavior**:
- Accepts 1 or more positional file path arguments
- Reads from stdin to restore previous table state (if piped)
- Starts with empty table if stdin not piped
- Merges all input files into table
- Writes serialized table to stdout (if piped)
- Errors to stderr with non-zero exit code

**Examples**:
```bash
# Single file, start fresh
dconv input.txt

# Multiple files, merge all
dconv file1.txt file2.txt file3.txt

# With encoding and format specification
dconv -e gbk -f sogou sogou_dict.txt

# Piped workflow (merge)
dconv file1.txt | dconv -o merged.txt
```

### Output Mode

**Purpose**: Write in-memory table to file in specified format.

**Invocation**:
```bash
dconv -o [OPTIONS] <OUTPUT_FILE>
```

**Behavior**:
- Accepts exactly 1 positional file path argument (output destination)
- Reads from stdin to restore table state (if piped)
- Starts with empty table if stdin not piped (results in empty output)
- Writes table to output file in specified format
- Errors to stderr with non-zero exit code

**Examples**:
```bash
# Write to default (YAML) format
dconv -o output.yaml

# Write to Rime format with UTF-8 encoding
dconv -o rime_dict.txt -f rime -e utf8

# Piped workflow (convert)
dconv sogou.txt -f sogou | dconv -o rime.txt -f rime
```

## Options

### `-o`, `--output`

**Type**: Flag (no value)
**Default**: Input mode
**Description**: Switch to output mode

**Behavior**:
- When present: tool operates in output mode
- When absent: tool operates in input mode

**Example**:
```bash
dconv -o output.txt    # Output mode
dconv input.txt        # Input mode (default)
```

### `-e`, `--encoding`

**Type**: String
**Default**:
- Input mode: Auto-detect
- Output mode: UTF-8
**Description**: Specify character encoding

**Supported Values**: `utf-8`, `utf8`, `gbk`, `gb2312`, `big5`, etc.

**Behavior**:
- **Input mode**: Use specified encoding instead of auto-detection
- **Output mode**: Encode output file with specified encoding
- Invalid or unsupported encoding: Error to stderr, exit code 1

**Examples**:
```bash
dconv -e gbk file.txt
dconv -o output.txt -e utf-8
```

### `-f`, `--format`

**Type**: String
**Default**: `default`
**Description**: Specify file format

**Supported Values**:
- `default` or `yaml` - YAML format with weights and multi-value support
- `sogou` - Sogou TSV format (2 columns, no weights, no multi-value)
- `rime` - Rime TSV format (2-3 columns, weights, no multi-value)

**Behavior**:
- Determines which Format implementation to use
- Case-insensitive (e.g., `SOGOU`, `Sogou`, `sogou` all valid)
- Unknown format: Error to stderr, exit code 1

**Examples**:
```bash
dconv -f sogou sogou_dict.txt
dconv -o output.txt -f rime
```

## Positional Arguments

### Input Mode: FILES

**Type**: File path (1 or more required)
**Description**: Input dictionary files to read

**Validation**:
- Minimum 1 file required
- All files must exist (error if missing)
- All files must be readable (error if permission denied)

**Examples**:
```bash
dconv file1.txt                    # 1 file (valid)
dconv file1.txt file2.txt         # 2 files (valid)
dconv                              # Error: no files provided
dconv nonexistent.txt              # Error: file not found
```

### Output Mode: OUTPUT

**Type**: File path (exactly 1 required)
**Description**: Output file path to write

**Validation**:
- Exactly 1 file required
- File is created if doesn't exist
- File is overwritten if exists
- Parent directory must exist (error if invalid path)
- Must have write permission (error if permission denied)

**Examples**:
```bash
dconv -o output.txt                # 1 file (valid)
dconv -o file1.txt file2.txt       # Error: too many arguments
dconv -o                           # Error: no output file specified
```

## Exit Codes

| Code | Meaning |
|------|---------|
| 0    | Success (all operations completed) |
| 1    | Error (any error condition) |

## Error Messages

All errors written to stderr with clear, actionable information:

### File Not Found
```bash
$ dconv nonexistent.txt
Error: File not found: 'nonexistent.txt'
```

### Encoding Error
```bash
$ dconv -e invalid-enc file.txt
Error: Unsupported encoding: 'invalid-enc'
```

### Format Error
```bash
$ dconv -f unknown file.txt
Error: Unknown format: 'unknown'
```

### Parse Error
```bash
$ dconv malformed.txt
Error: Failed to parse line 42: invalid TSV format
```

## Pipelining Examples

### Convert Sogou to Rime
```bash
dconv -f sogou sogou_dict.txt | dconv -o rime_dict.txt -f rime
```

### Merge Multiple Sogou Files
```bash
dconv sogou1.txt | dconv sogou2.txt | dconv sogou3.txt | dconv -o merged.txt
```

### Convert to YAML, Edit, Convert Back
```bash
dconv -f rime rime_dict.txt | dconv -o temp.yaml
# Edit temp.yaml
dconv temp.yaml | dconv -o rime_updated.txt -f rime
```

### Chain Multiple Conversions
```bash
dconv -f sogou file1.txt | dconv -o intermediate.txt -f default
dconv intermediate.txt | dconv -o final.txt -f rime
```

## File Redirection Policy

**IMPORTANT**: File redirection operators (`>`, `>>`) are **NOT supported** for dconv output.

### Why Redirection Is Not Supported

dconv uses stdout for **binary serialized table data** (bincode format), not human-readable text. This design enables:
- Multi-stage piping workflows where each stage can add/merge data
- Separation of formatted output (via `-o` flag) from intermediate data (via stdout)
- Unix-idiomatic composition without temporary files

### Correct: Piping Workflows
```bash
# ✅ CORRECT: Pipe binary data between invocations
dconv -f sogou file1.txt | dconv -f rime file2.txt | dconv -o output.txt

# ✅ CORRECT: Output mode writes formatted file, passes binary to stdout
dconv -f sogou input.txt | dconv -o output.yaml
# output.yaml contains YAML (human-readable)
# stdout contains binary data (for further piping)
```

### Incorrect: File Redirection
```bash
# ❌ INCORRECT: Redirecting binary data creates unreadable file
dconv -f sogou file1.txt > intermediate.bin
# intermediate.bin contains binary serialized data (not human-readable)

# ❌ INCORRECT: Appending binary data corrupts the stream
dconv -f sogou file1.txt >> data.bin
# data.bin becomes corrupted (multiple binary streams concatenated)
```

### Supported Workflows

1. **Convert format**: `dconv -f sogou input.txt | dconv -o output.txt -f rime`
2. **Merge files**: `dconv file1.txt | dconv file2.txt | dconv -o merged.txt`
3. **Change encoding**: `dconv -e gbk input.txt | dconv -o output.txt -e utf-8`
4. **Extract for editing**: `dconv -f rime input.txt | dconv -o editable.yaml`

All workflows use **piping (`|`)**, not redirection (`>`, `>>`).

## Unix Philosophy Compliance

### Silent on Success
```bash
$ dconv input.txt | dconv -o output.txt
# No output (success)
$ echo $?
0
```

### Errors to Stderr
```bash
$ dconv input.txt | dconv -o output.txt 2>errors.log
# errors.log contains any error messages
```

### Piping Composable
```bash
# Each invocation is a simple transformation
cat *.txt | dconv -f sogou /dev/stdin | dconv -o merged.txt
```

## Version Information

```bash
$ dconv --version
dconv 0.1.0
```

## Help

```bash
$ dconv --help
Input method code table converter

Usage:
  dconv [OPTIONS] [FILES]...        # Input mode (read files)
  dconv -o [OPTIONS] <OUTPUT>       # Output mode (write file)

Options:
  -o, --output              Output mode
  -e, --encoding <ENC>      Character encoding [default: auto-detect (input), utf-8 (output)]
  -f, --format <FMT>        File format [default: default] [possible values: default, sogou, rime]
  -h, --help                Show this help message
  -V, --version             Show version information

Arguments:
  [FILES]...                Input files (input mode, 1+ required)
  <OUTPUT>                  Output file (output mode, 1 required)
```

## Test Scenarios

### TC1: Input Mode Single File
```bash
$ dconv test_data/sogou_sample.txt -f sogou
# Success: reads file, outputs table to stdout
```

### TC2: Input Mode Multiple Files
```bash
$ dconv file1.txt file2.txt file3.txt
# Success: merges all files, outputs to stdout
```

### TC3: Output Mode with Piped Input
```bash
$ dconv file1.txt | dconv -o output.txt
# Success: writes merged table to output.txt
```

### TC4: Format Conversion
```bash
$ dconv -f sogou sogou.txt | dconv -o rime.txt -f rime
# Success: converts sogou to rime format
```

### TC5: Encoding Specification
```bash
$ dconv -e gbk gbk_file.txt | dconv -o utf8_file.txt -e utf-8
# Success: converts encoding during pipeline
```

### TC6: Error - No Input Files
```bash
$ dconv
Error: At least one input file required (exit code: 1)
```

### TC7: Error - Multiple Output Files
```bash
$ dconv -o file1.txt file2.txt
Error: Output mode accepts exactly one file (exit code: 1)
```

### TC8: Error - File Not Found
```bash
$ dconv nonexistent.txt
Error: File not found: 'nonexistent.txt' (exit code: 1)
```
