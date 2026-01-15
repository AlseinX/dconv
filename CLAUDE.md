# dconv Development Guidelines

Auto-generated from all feature plans. Last updated: 2026-01-16

## Active Technologies
- Rust 1.75+ (stable toolchain) + clap (CLI), serde (serialization), bincode (binary format), anyhow/error handling (001-input-method-converter)
- Files (input method dictionaries in TSV/YAML formats) (001-input-method-converter)

- Rust 1.75+ (using stable Rust toolchain) (001-input-method-converter)

## Project Structure

```text
src/
tests/
```

## Commands

cargo test [ONLY COMMANDS FOR ACTIVE TECHNOLOGIES][ONLY COMMANDS FOR ACTIVE TECHNOLOGIES] cargo clippy

## Code Style

Rust 1.75+ (using stable Rust toolchain): Follow standard conventions

## Recent Changes
- 001-input-method-converter: File redirection policy clarified - documentation updated to state that file redirection (`>`, `>>`) is not supported; only piping dconv commands is supported (2026-01-16)
  - See: plan.md, tasks-file-redirection-removal.md
  - FR-012 updated with explicit note about unsupported file redirection
  - quickstart.md and contracts/cli-commands.md include prominent warnings
  - **BUG FIX**: Added `stdout().flush()` calls in src/cli/mod.rs to fix hanging issue when stdout is redirected/piped
- 001-input-method-converter: Added Rust 1.75+ (stable toolchain) + clap (CLI), serde (serialization), bincode (binary format), anyhow/error handling

- 001-input-method-converter: Added Rust 1.75+ (using stable Rust toolchain)

<!-- MANUAL ADDITIONS START -->
## Development Principles

This project follows a **Constitution** (`.specify/memory/constitution.md`) with 10 core principles that all development MUST comply with:

1. **Explicit Behavior** - Only implement explicitly requested features
2. **Performance Consciousness** - Avoid unnecessary clones/collections
3. **Standard Library Preference** - Use std over external crates when possible
4. **Rust Alignment** - Follow idiomatic Rust patterns and latest edition
5. **Memory Safety** - No unsafe code permitted
6. **Code Organization** - Keep functions <50 lines, modules <300 lines
7. **Specification Management** - Amend existing specs rather than creating new ones
8. **Function Matrix Completeness** - All declared features must be fully implemented
9. **Encapsulation** - No trivial getter/setter methods on public fields
10. **Dead Code Elimination** - All code MUST be reachable from main.rs; remove unused code immediately

**Key Requirement**: Before submitting changes, verify:
- No dead code (`cargo clippy --dead_code`)
- All modules reachable from main.rs
- No commented-out code blocks
- Tests exist only for code that is actively used

See `.specify/memory/constitution.md` for the complete specification.
<!-- MANUAL ADDITIONS END -->
