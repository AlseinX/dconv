# Implementation Plan: Unix-style Input Method Code Table Converter

**Branch**: `001-input-method-converter` | **Date**: 2026-01-16 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `/specs/001-input-method-converter/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

Remove all tests and documentation that use file redirection (`>`, `>>`) to write to binary files, ensuring that only piping dconv commands (`|`) is supported for workflow composition.

This change clarifies the existing specification (FR-012, FR-033) which states that:
- dconv writes binary serialized data to stdout (not human-readable text)
- File redirection of binary stdout is not supported
- Output files are only created via the `-o` flag in output mode
- Piping (`|`) must be used for workflow composition

See spec.md FR-012 for the complete policy statement.

## Technical Context

**Language/Version**: Rust 1.75+ (stable toolchain)
**Primary Dependencies**: clap (CLI), serde (serialization), bincode (binary format), anyhow/error handling
**Storage**: Files (input method dictionaries in TSV/YAML formats)
**Testing**: cargo test (unit tests in src/, integration tests in tests/)
**Target Platform**: Unix-like systems (Linux, macOS, BSD) with stdin/stdout piping support
**Project Type**: Single CLI binary (src/)
**Performance Goals**: <1s for 10k entries, <5s for merging 5 files
**Constraints**: Memory usage proportional to in-memory table size (not multiplied by pipe stages)
**Scale/Scope**: ~10 files in src/, ~200 LOC in core modules, ~500 LOC total

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

**Required Compliance Gates**:

- [x] **Explicit Behavior**: User explicitly requested removal of file redirection tests and enforcement of piping-only workflows
- [x] **Performance Consciousness**: Removing redirection tests reduces test execution overhead; no design changes needed
- [x] **Std Library Preference**: Using std::fs::File for I/O (already in use), no new external crates needed
- [x] **Rust Alignment**: Following Rust API guidelines, idiomatic patterns, using latest stable Rust edition (2024)
- [x] **Memory Safety**: No unsafe code - all tests and code use safe Rust
- [x] **Code Organization**: Functions decomposed (<50 lines), modules focused (<300 lines)
- [x] **Specification Management**: Amending existing specification (not creating new one) - clarifying that file redirection is not supported
- [x] **Function Matrix Completeness**: No new features added - only removing unsupported usage patterns

**No violations** - This change removes test cases that use unsupported patterns (file redirection to write binary data), ensuring the codebase matches the specification that only piping dconv commands is supported.

## Project Structure

### Documentation (this feature)

```text
specs/001-input-method-converter/
├── plan.md              # This file (/speckit.plan command output)
├── research.md          # Phase 0 output (/speckit.plan command)
├── data-model.md        # Phase 1 output (/speckit.plan command)
├── quickstart.md        # Phase 1 output (/speckit.plan command)
├── contracts/           # Phase 1 output (/speckit.plan command)
└── tasks.md             # Phase 2 output (/speckit.tasks command - NOT created by /speckit.plan)
```

### Source Code (repository root)

```text
# Single project structure
src/
├── cli/              # CLI argument parsing and orchestration
│   ├── mod.rs       # Main CLI run function with input/output modes
│   ├── args.rs      # Command-line argument definitions
│   └── io.rs        # Stdin/stdout detection helpers
├── core/            # Core data structures and logic
│   ├── mod.rs       # Module exports (Table, Entry types)
│   ├── table.rs     # In-memory table representation
│   ├── entry.rs     # Entry type definition
│   └── merge.rs     # Merge, render, and flatten logic (with unit tests)
├── format/          # Format handlers (trait + implementations)
│   ├── mod.rs       # Format trait and registry
│   ├── default.rs   # YAML format implementation
│   ├── sogou.rs     # Sogou TSV format implementation
│   └── rime.rs      # Rime TSV format implementation
└── encoding/        # Encoding detection and conversion
    ├── mod.rs       # Module exports
    ├── detect.rs    # Encoding detection logic
    └── convert.rs   # Encoding conversion utilities

tests/
├── integration/     # Integration tests (CLI workflows)
└── unit/            # Unit tests (module-level testing)
```

**Structure Decision**: Single project structure chosen because this is a CLI tool with a single binary artifact. The modular organization separates concerns (CLI, core logic, formats, encoding) while maintaining simplicity. Integration tests verify end-to-end workflows; unit tests validate individual functions.

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

No violations - N/A
