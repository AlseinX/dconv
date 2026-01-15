# Feature Specification: Unix-style Input Method Code Table Converter

**Feature Branch**: `001-input-method-converter`
**Created**: 2026-01-15
**Status**: Draft
**Input**: User description: "this is a unix-style command line tool to convert or merge input method's code table..."

## Clarifications

### Session 2026-01-15

- Q: When merging data from stdin and a file, if the same code-value pair appears in both, what should happen? → A: Deduplicate values by keeping the one with the highest weight; if weights are equal, keep the one that appears first (amended from original answer of keeping both instances)

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Convert Sogou Format to Default Format (Priority: P1)

A user has a Sogou cell dictionary file (TSV format) and wants to convert it to the default YAML format for editing and reuse.

**Why this priority**: This is the core conversion capability - enables format interoperability, which is the primary value of the tool.

**Independent Test**: Can be tested by converting a Sogou TSV file to default YAML format and verifying the output contains all codes with values correctly mapped.

**Acceptance Scenarios**:

1. **Given** a Sogou TSV file with valid code-value pairs, **When** the tool runs in output mode with default format, **Then** the tool writes YAML to stdout with codes as property names and values as property values
2. **Given** a Sogou TSV file with duplicate codes (multiple entries for same code), **When** the tool runs in output mode, **Then** each code-value pair is written as a separate line maintaining input order
3. **Given** an empty Sogou TSV file, **When** the tool runs in output mode, **Then** the tool outputs an empty YAML document

---

### User Story 2 - Convert Rime Format to Default Format (Priority: P2)

A user has a Rime dictionary file (TSV format with optional weight column) and wants to convert it to the default YAML format preserving weight information.

**Why this priority**: Extends conversion capability to support weighted entries, enabling migration from Rime while maintaining prioritization data.

**Independent Test**: Can be tested by converting a Rime TSV file with weights to default YAML format and verifying weights are preserved as YAML tags.

**Acceptance Scenarios**:

1. **Given** a Rime TSV file with entries having weights, **When** the tool runs in output mode with default format, **Then** the YAML output includes weights as tags on corresponding values
2. **Given** a Rime TSV file with entries without weights, **When** the tool runs in output mode, **Then** the YAML output includes values without tags
3. **Given** a Rime TSV file with mixed weighted and unweighted entries for the same code, **When** the tool runs in output mode, **Then** the YAML output preserves all values with proper weight tags and ordering

---

### User Story 3 - Merge Multiple Dictionary Files (Priority: P3)

A user has multiple Sogou or Rime dictionary files and wants to merge them into a single default format file, combining entries for the same code.

**Why this priority**: Enables workflow automation through piping - users can chain multiple invocations to accumulate data from multiple sources.

**Independent Test**: Can be tested by piping multiple tool invocations, each reading a different file, and verifying the final output contains all codes and values from all input files.

**Acceptance Scenarios**:

1. **Given** two Sogou TSV files with different codes, **When** the user pipes two invocations reading each file, **Then** the final output contains all codes from both files
2. **Given** two Rime TSV files with overlapping codes and duplicate values, **When** the user pipes two invocations reading each file, **Then** the final output contains deduplicated values for each code, keeping the highest-weighted instance (or first occurrence if weights are equal), with weights properly preserved and sorted by weight
3. **Given** an in-memory table passed from stdin, **When** an invocation reads a file and outputs to stdout, **Then** the output combines the stdin table with the file data

---

### User Story 4 - Convert Default Format to Rime Format (Priority: P4)

A user has a default YAML dictionary file with multiple values per code (some with weights) and wants to convert it to Rime TSV format for use in Rime input method.

**Why this priority**: Completes the bidirectional conversion capability, allowing users to both import from and export to Rime format.

**Independent Test**: Can be tested by converting a default YAML file with multiple weighted values to Rime TSV and verifying the output is flattened with weights in the third column.

**Acceptance Scenarios**:

1. **Given** a default YAML file with codes having multiple weighted values, **When** the tool runs in output mode with rime format, **Then** the TSV output flattens each value into separate lines sorted by weight (highest first), with weight in column 3
2. **Given** a default YAML file with codes having multiple unweighted values, **When** the tool runs in output mode with rime format, **Then** the TSV output flattens each value into separate lines maintaining original order, without column 3
3. **Given** a default YAML file with codes having single values, **When** the tool runs in output mode with rime format, **Then** the TSV output writes one line per code with value and code in columns 1 and 2

---

### Edge Cases

- What happens when the input file contains invalid encoding?
  - Tool MUST output an error message to stderr and exit with non-zero status
- What happens when a file does not exist?
  - Tool MUST output an error message to stderr and exit with non-zero status
- What happens when stdin is piped but contains invalid data?
  - Tool MUST output an error message to stderr and exit with non-zero status
- What happens when output format requires flattening but a code has no values?
  - Tool MUST skip codes with no values during output
- What happens when multiple values have the same weight?
  - Tool MUST preserve the original order from the in-memory table
- What happens when encoding detection fails?
  - Tool MUST fail with an error message instructing user to specify encoding explicitly with `-e` flag
- What happens when no files are provided to input operation?
  - Tool MUST output an error message to stderr and exit with non-zero status
- What happens when output operation receives multiple positional arguments?
  - Tool MUST output an error message to stderr and exit with non-zero status
- What happens when the same code-value pair appears in both stdin table and input file?
  - Tool MUST deduplicate by keeping the instance with the highest weight; if weights are equal, keep the one that appears first in the merge sequence

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Tool MUST support input mode (default, no `-o` flag) and output mode (with `-o` flag)
- **FR-002**: Input mode MUST accept at least one positional file path argument, read files in specified format via `-f`, and write serialized table to stdout
- **FR-003**: Output mode MUST accept exactly one positional file path argument (output file), read serialized table from stdin, and write formatted output to the specified file and serialized table to stdout
- **FR-004**: Tool MUST support `--encoding` or `-e` flag to specify file encoding for both input and output modes
- **FR-005**: Tool MUST support `--format` or `-f` flag to specify format for both input and output modes
- **FR-006**: When `--encoding` is not specified, input mode MUST auto-detect encoding and fail with error if detection cannot determine encoding; output mode assumes data is already in the correct internal encoding
- **FR-007**: When `--format` is not specified, tool MUST default to "default" format
- **FR-008**: Tool MUST read from stdin to restore in-memory table when stdin is piped
- **FR-009**: Tool MUST write in-memory table to stdout when stdout is piped
- **FR-010**: When stdin is not piped in input mode, tool MUST start with an empty in-memory table
- **FR-011**: When stdin is not piped in output mode, tool MUST output empty data (zero-length binary serialized table representing an empty Table with no entries)
- **FR-012**: Tool MUST use stdout exclusively for in-memory table data (serialized format)
  - **NOTE**: File redirection operators (`>`, `>>`) are NOT supported for stdout because it contains binary serialized data, not human-readable text
  - Output files are ONLY created via the `-o` flag in output mode (see FR-003)
  - Piping (`|`) MUST be used for workflow composition (see FR-033)
- **FR-013**: Tool MUST use stderr for all human-readable messages including errors
- **FR-014**: Tool MUST work silently unless there is an error (no progress messages)
- **FR-015**: Tool MUST implement format support as a dynamically dispatched trait with format registry mapping format tags to implementations
- **FR-016**: Each format implementation MUST support both reading and writing
- **FR-017**: In-memory table MUST be a hashmap mapping codes (strings) to sequential values (list of value-weight pairs)
- **FR-018**: Each value MUST be a string with an optional weight (integer)
- **FR-019**: When reading from a file, tool MUST merge data into existing in-memory table from stdin by merging records with the same code, deduplicating values by keeping the one with the highest weight; if weights are equal, keep the one that appears first in the merge sequence
- **FR-020**: When writing to a file, tool MUST serialize in-memory table to specified format
- **FR-021**: For formats not supporting weights, tool MUST render values by sorting by weight (highest first, unweighted last), preserving original order for equal weights
- **FR-022**: For formats not supporting multiple values, tool MUST flatten records after rendering, creating one line per value-code pair in rendered order
- **FR-023**: Default format MUST be YAML-based, support multiple values and weights
- **FR-024**: Default format MUST represent each code as a YAML property name
- **FR-025**: Default format MUST represent a single value as the property value directly
- **FR-026**: Default format MUST represent multiple values as an array, with weights as YAML tags when present
- **FR-027**: Sogou format MUST be TSV-based, support no weights or multiple values
- **FR-028**: Sogou format MUST have 2 columns: value (column 1), code (column 2)
- **FR-029**: Sogou format MUST NOT have a header row
- **FR-030**: Rime format MUST be TSV-based, support weights but not multiple values
- **FR-031**: Rime format MUST have 2-3 columns: value (column 1), code (column 2), optional weight (column 3)
- **FR-032**: Rime format MUST NOT have a header row
- **FR-033**: Tool MUST support piping multiple invocations to build workflows

### Key Entities

- **In-Memory Table**: HashMap mapping codes to sequences of values, each with optional weight. Represents the accumulated state across piped invocations.
- **Code**: String identifier representing an input method code (e.g., "a", "zhong", "ni hao")
- **Value**: String representing the text output for a given code
- **Weight**: Optional integer representing priority/frequency of a value, higher values appear first
- **Format Implementation**: Trait defining how to read from and write to a specific file format
- **Format Registry**: Mapping from format tags (enum) to format implementations
- **Rendering**: Process of sorting values by weight and removing weight information for formats that don't support weights
- **Flattening**: Process of expanding multiple values for a code into separate records for formats that don't support multiple values
- **Deduplication**: Process of merging duplicate values for the same code by keeping the instance with the highest weight; if weights are equal, keeping the one that appears first in the merge sequence

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Users can convert a Sogou dictionary file to default format in under 1 second for files up to 10,000 entries
- **SC-002**: Users can convert a Rime dictionary file to default format preserving weights in under 1 second for files up to 10,000 entries
- **SC-003**: Users can merge 5 dictionary files through piping in under 5 seconds total
- **SC-004**: Tool correctly handles files with duplicate codes and values, deduplicating by keeping the highest-weighted instance (or first occurrence if weights are equal)
- **SC-005**: Tool correctly handles files with mixed weighted and unweighted entries
- **SC-006**: Tool outputs valid YAML that can be parsed by standard YAML parsers
- **SC-007**: Tool outputs valid TSV that can be read by standard TSV parsers
- **SC-008**: Tool provides clear error messages for missing files, invalid encoding, or invalid format
- **SC-009**: Tool exits with non-zero status on error, zero status on success
- **SC-010**: Tool consumes memory proportional to the size of the in-memory table (not multiplied by number of piped invocations)

## Assumptions

- Standard Unix shell with pipe support is available (e.g., bash, sh, zsh)
- Standard input/output streams (stdin/stdout) are available for piping
- Files are encoded in common encodings (UTF-8, GBK, GB2312, Big5, etc.) that can be auto-detected
- Input files are well-formed according to their specified format
- Weight values are non-negative integers
- Codes and values do not contain newline characters within them
- Output files can be created/overwritten in the specified location
- File system permissions allow reading input files and writing output files
