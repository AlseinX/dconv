<!--
SYNC IMPACT REPORT
==================
Version: 1.7 → 1.8 (MINOR - added Principle XIII: Professional Documentation Standards)

Modified Principles:
  - None (this version adds a new principle)

Added Sections:
  - XIII. Professional Documentation Standards with requirements and examples

Removed Sections:
  - None

Templates Updated:
  ✅ .specify/templates/plan-template.md (added Principle XIII gate)
  ✅ .specify/templates/spec-template.md (added documentation standards guidance)
  ✅ .specify/templates/tasks-template.md (added documentation audit task)

Implementation Complete (v1.7):
  ✅ Replaced FormatTag::from_str() with std::str::FromStr trait implementation
  ✅ Updated all call sites to use .parse::<FormatTag>() instead of FormatTag::from_str()
  ✅ Verified all tests pass (14 tests: 4 unit + 10 integration)
  ✅ Build verified: No compilation errors
  ✅ Codebase audit: No other custom methods with std trait equivalents found

Implementation Complete (v1.8):
  ✅ Added Principle XIII: Professional Documentation Standards
  ✅ Updated Code Review Requirements to include Principle XIII check
  ✅ Updated all templates to include Principle XIII
  ✅ Templates synchronized with constitution v1.8

Follow-up TODOs:
  - Audit existing documentation for AI agent references
  - Review git history for commits with AI attribution (informational only - do not modify)

Implementation Fixes (v1.6):
  - Removed lib.rs file and migrated modules to src/main.rs private structure
  - Removed dead code: `deserialize_table()` function from src/core/table.rs (unused)
  - Removed dead code: `Stdio` import from tests/workflow_tests.rs (unused)
  - Removed dead code: supports_weights() and supports_multiple_values() from Format trait
  - Changed Format trait from Box<dyn> to &mut dyn to avoid unnecessary allocation
  - Removed "yaml" alias from FormatTag::from_str() (violated Principle I)
  - Build verified: All tests pass after changes
  - Clippy verified: Reduced dead code warnings
-->

# dconv Constitution

## Core Principles

### I. Explicit Behavior Requirements
**Rule**: NEVER add any purposeful behavior unless explicitly requested within a specify command.

**Requirements**:
- All behaviors MUST be explicitly commanded by the user
- If a behavior is required as a dependency of a commanded behavior, the agent MUST prompt to ask if it should be added
- No autonomous feature additions or "helpful" extras beyond explicit requirements
- Assumptions about desired behavior MUST be validated before implementation
- Error conditions MUST be reported to the user, not silently masked with fallbacks

**Rationale**: Prevents scope creep and ensures the codebase exactly reflects user intent, avoiding unexpected features that increase maintenance burden without explicit value.

**Classic Violation Example**:
In the initial implementation, `detect_encoding()` automatically fell back to UTF-8 when encoding detection failed:
```rust
// Default to UTF-8 if no BOM and not valid UTF-8
"utf-8".to_string()
```
This violated Principle I because:
1. The spec never asked for automatic UTF-8 fallback
2. It masked encoding errors by making assumptions
3. It prevented users from knowing their files couldn't be properly decoded
4. It added "helpful" behavior without explicit command

**Correct Approach**: Return an error when detection fails, requiring the user to explicitly specify encoding if needed.

### II. Performance Consciousness
**Rule**: Avoid unnecessary performance costs including clones, collections, and string conversions.

**Requirements**:
- Prefer borrowing over cloning where possible
- Avoid intermediate collections unless necessary for the algorithm
- Minimize `to_string()` conversions and string allocations
- Prefer iterators over `collect()` when results can be consumed lazily
- Profile before optimizing, but design with performance awareness

**Rationale**: Rust's zero-cost abstractions and ownership system enable high-performance code. Unnecessary allocations and copies negate these advantages and create avoidable runtime overhead.

### III. Standard Library Preference
**Rule**: If the agent needs functionality provided by an external crate, and Rust's standard library provides it, use the std library.

**Requirements**:
- Default to `std` for all functionality available in the standard library
- Only use external crates when they provide enhanced functionality or performance beyond std
- When an external crate appears beneficial, prompt the user for approval before adding it
- Document the justification for any external dependencies

**Rationale**: Minimizes dependency bloat, reduces attack surface, simplifies compilation, and leverages the extensively tested standard library. External dependencies should provide clear, measurable value.

### IV. Rust Alignment
**Rule**: Align to Rust's code guidelines and idiomatic patterns.

**Requirements**:
- Follow Rust API guidelines (https://rust-lang.github.io/api-guidelines/)
- Use idiomatic Rust patterns (Result, Option, iterators, pattern matching)
- Prefer composition over inheritance
- Leverage the type system for correctness (newtypes, enums for state machines)
- Follow standard naming conventions and formatting (rustfmt)
- Use the latest stable Rust edition for all new code
- Update to new Rust editions when they become stable
- Leverage edition features for cleaner, more modern syntax

**Rationale**: Idiomatic code is more readable, maintainable, and performs better. Following community standards ensures code is accessible to Rust developers and leverages the language's design intent. Using the latest Rust editions ensures access to modern language features, improved error messages, and evolving best practices.

### V. Memory Safety
**Rule**: This project MUST ban unsafe code globally.

**Requirements**:
- NO `unsafe` blocks permitted anywhere in the codebase
- If unsafe appears necessary, first search for safe alternatives
- If truly unavoidable, prompt for explicit user approval with justification
- Document why no safe alternative exists when unsafe is considered
- Prefer safe abstractions from trusted crates over writing unsafe code

**Rationale**: Rust's primary value is memory safety without garbage collection. Unsafe code undermines this guarantee and should only exist in exceptional circumstances with full justification.

### VI. Code Organization
**Rule**: No long functions or huge modules are allowed.

**Requirements**:
- Functions MUST be decomposed into smaller, well-named helper functions
- Complex logic belongs in separate modules with clear responsibilities
- Apply single responsibility principle at function and module level
- Prefer depth (many small modules) over breadth (few large modules)
- Extract reusable components into their own modules

**Rationale**: Small, focused functions and modules are easier to test, understand, debug, and maintain. Large code units hide complexity and create nesting that impedes comprehension.

### VII. Specification Management
**Rule**: When executing specify commands, prefer amending the existing specification rather than creating new ones.

**Requirements**:
- When processing a specify command, amend the existing specification
- Only create a new specification when explicitly commanded by the user
- Document amendments clearly with version history and change rationale

**Rationale**: Prevents specification sprawl and maintains coherent feature documentation. Amending the existing spec keeps related functionality together and reduces cognitive overhead when tracking feature evolution across multiple documents.

### VIII. Function Matrix Completeness
**Rule**: All declared feature combinations MUST be fully implemented - no partial or "unsupported" implementations permitted.

**Requirements**:
- When a specification declares a function matrix or capability set (e.g., format support for read/write, weights, multiple values), EVERY combination MUST be implemented
- Agents CANNOT mark combinations as "unsupported", "TODO", or "not implemented" after implementation begins
- If a combination is truly infeasible, the specification MUST be amended to remove that requirement BEFORE implementation starts
- Feature flags or conditional compilation that bypass declared capabilities are prohibited
- Implementation MUST match specification exactly - no silent reductions in scope

**Rationale**: Ensures the delivered product exactly matches what was specified. Partial implementations create technical debt, user confusion, and maintenance burden. This principle forces either complete implementation or explicit specification amendment before coding begins.

**Classic Violation Example**:
FR-016 states "Each format implementation MUST support both reading and writing," but SogouFormat was implemented with read() support while write() returned a "not implemented" error. This violated Principle VIII because:
1. The specification explicitly required bidirectional support
2. The agent unilaterally decided to make write() "unsupported" without amending the spec
3. Users who relied on the specification now encounter unexpected limitations
4. The function matrix shows SogouFormat as read/write capable, but the implementation does not deliver this

**Correct Approach**: Either (a) implement SogouFormat::write() to fulfill FR-016, or (b) amend the specification to make SogouFormat read-only before implementation begins.

### IX. Encapsulation
**Rule**: NEVER add direct field accessor methods (getters/setters) on public struct fields.

**Requirements**:
- Public struct fields MUST NOT have getter methods (e.g., `get_field()`, `field()`)
- Public struct fields MUST NOT have setter methods (e.g., `set_field()`, `mut_field()`)
- Direct field access via `struct.field` syntax is acceptable and preferred
- Encapsulation SHOULD be achieved through:
  - Privacy modifiers (make fields `pub` only when direct access is intended)
  - Builder pattern for complex construction
  - Method-based APIs that operate on internal state without exposing it
- If external read-only access to internal state is needed, prefer:
  - Returning derived values rather than internal field references
  - Iterator-based APIs that yield computed results
  - View/observer patterns instead of direct getters

**Rationale**: Getter and setter methods add unnecessary boilerplate without providing true encapsulation. In Rust, direct field access (`struct.field`) is idiomatic and provides the same visibility control as getter/setter methods in other languages. True encapsulation comes from designing APIs that expose behavior, not data fields. When internal state must be accessed, methods should compute and return derived values rather than exposing raw fields.

**Rust Idiomatic Approach**:
```rust
// ❌ AVOID: Trivial getter on public field
pub struct Table {
    pub entries: HashMap<String, Vec<Entry>>,
}

impl Table {
    pub fn get_entries(&self) -> &HashMap<String, Vec<Entry>> {
        &self.entries
    }
}

// ✅ PREFERRED: Direct field access (idiomatic)
pub struct Table {
    pub entries: HashMap<String, Vec<Entry>>,
}

// Usage: table.entries rather than table.get_entries()

// ✅ ALSO GOOD: Method that computes derived value
impl Table {
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    pub fn codes(&self) -> impl Iterator<Item = &String> {
        self.entries.keys()
    }
}
```

**When to Use Methods Instead of Public Fields**:
- Validation logic must run before setting a value
- Computed or derived values need to be exposed
- Internal state is complex and should be hidden
- Borrowing checker constraints require method-based access
- Future refactoring may change internal representation

**Classic Violation Example**:
Adding trivial getters that wrap public fields:
```rust
pub struct Entry {
    pub value: String,
    pub weight: Option<u64>,
}

impl Entry {
    pub fn get_value(&self) -> &String { &self.value }
    pub fn get_weight(&self) -> Option<u64> { self.weight }
    pub fn set_value(&mut self, value: String) { self.value = value }
}
```
This violates Principle IX because:
1. The fields are already public, so methods provide no additional encapsulation
2. It adds boilerplate code without value
3. It's unidiomatic in Rust (use `entry.value` directly)
4. It makes the API more verbose than necessary

**Correct Approach**: Either keep fields public and use direct access, or make fields private and provide meaningful methods:
```rust
// Option 1: Public fields with direct access
pub struct Entry {
    pub value: String,
    pub weight: Option<u64>,
}

// Option 2: Private fields with meaningful API
pub struct Entry {
    value: String,
    weight: Option<u64>,
}

impl Entry {
    pub fn new(value: String, weight: Option<u64>) -> Self {
        Self { value, weight }
    }

    pub fn display_value(&self) -> &str {
        &self.value
    }

    pub fn effective_weight(&self) -> u64 {
        self.weight.unwrap_or(0)
    }
}
```

### X. Dead Code Elimination
**Rule**: Code and tests that are not used directly or indirectly by main.rs MUST be removed.

**Requirements**:
- All code MUST be reachable from main.rs through direct or indirect calls
- Test files MUST only exist for code that is used by the application
- When removing unused code, associated tests MUST also be removed
- Dead code detection tools (e.g., `cargo clippy --dead_code`) SHOULD be used regularly
- Conditional compilation (feature flags) MUST be used instead of commenting out code
- No "commented out" code blocks or disabled tests left in the codebase

**Rationale**: Dead code increases maintenance burden, confuses new contributors, and creates a false impression of functionality. It also inflates documentation and testing requirements. By enforcing that all code must be reachable from main.rs, we ensure the codebase only contains actively used, tested, and maintained code. This aligns with principles of lean development and technical debt management.

**Direct vs Indirect Usage**:
- **Direct usage**: Code called explicitly from main.rs or its call tree
- **Indirect usage**: Code used by dependencies of main.rs (e.g., library code called by application code)
- **Test code**: Tests are considered "used by" the code they test, which must itself be reachable from main.rs

**Examples**:

✅ **CORRECT**: Remove unused function
```rust
// After refactoring, this helper is no longer called
fn unused_helper(x: i32) -> i32 {
    x + 1
}

// ❌ DO NOT leave it in codebase "just in case"
// ✅ DO remove the function and any associated tests
```

✅ **CORRECT**: Remove tests for deleted feature
```rust
// When feature_func() is removed, also remove:
mod tests {
    #[test]
    fn test_feature_func() {
        // This test must be deleted too
    }
}
```

❌ **INCORRECT**: Leave disabled code
```rust
// fn old_implementation() {
//     // This should be deleted, not commented out
// }
```

✅ **CORRECT**: Use feature flags for conditional code
```rust
#[cfg(feature = "experimental")]
fn experimental_feature() {
    // This is acceptable - conditional compilation
}
```

**Verification Process**:
1. Run `cargo clippy` with dead_code warnings
2. Use `cargo tree` to identify unused dependencies
3. Check for test files that test non-existent code
4. Verify all modules are reachable from main.rs import tree
5. Remove unused code and tests in same commit

**Classic Violation Example**:
After refactoring a format handler to remove deprecated format support:
```rust
// OldFormat is no longer used anywhere
pub struct OldFormat;

impl Format for OldFormat {
    fn name(&self) -> &str { "old" }
    // ...
}

// Tests were left behind
#[cfg(test)]
mod tests {
    #[test]
    fn test_old_format() {
        // Tests code that's not called from main.rs
    }
}
```
This violates Principle X because:
1. OldFormat is not reachable from main.rs
2. Tests exist for unused code, creating false impression of functionality
3. Dead code adds to maintenance burden without value

**Correct Approach**: Delete OldFormat implementation and all its tests in same commit:
```rust
// OldFormat deleted - code removed from codebase
// Tests for OldFormat also deleted
```

### XI. Binary-Only Target
**Rule**: This project MUST compile to a binary executable ONLY - no library target (lib.rs) permitted.

**Requirements**:
- NO `src/lib.rs` file permitted in the codebase
- All modules MUST be private to the binary crate (defined in src/main.rs or its module tree)
- Public API exports for external reuse are prohibited
- Testing MUST use the binary's private module structure (e.g., `mod tests { use super::*; }`)
- Cargo.toml MUST NOT configure [lib] section
- When refactoring from library to binary, all public exports become private or module-local

**Rationale**: This project is a CLI tool designed as an executable binary, not a reusable library. Maintaining a library target creates unnecessary abstraction boundaries, complicates the module structure, and implies an external API surface that doesn't exist. By enforcing binary-only compilation, we maintain clear project scope: a focused CLI tool, not a general-purpose library. This aligns with Unix philosophy of single-purpose tools.

**Binary vs Library Crate**:
- **Binary crate**: Compiled to an executable (src/main.rs), entry point is `main()`
- **Library crate**: Compiled for reuse by other crates (src/lib.rs), defines public API
- **This project**: Binary ONLY - no public API, no external consumers

**Examples**:

❌ **INCORRECT**: Library structure with public exports
```rust
// src/lib.rs (PROHIBITED)
pub mod cli;
pub mod core;
pub mod encoding;
pub mod format;

// src/main.rs uses library
fn main() {
    dconv::cli::run();
}
```

✅ **CORRECT**: Binary-only structure with private modules
```rust
// src/main.rs (ONLY source file in crate root)
mod cli;
mod core;
mod encoding;
mod format;

fn main() -> ExitCode {
    cli::run()
}

// Modules are private to the binary, no public API
```

✅ **CORRECT**: Testing private modules in binary crate
```rust
// src/cli/mod.rs
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_parsing() {
        // Can access private items via super::
    }
}
```

❌ **INCORRECT**: Library configuration in Cargo.toml
```toml
[package]
name = "dconv"

[lib]
name = "dconv"
path = "src/lib.rs"  # ← PROHIBITED

[[bin]]
name = "dconv"
path = "src/main.rs"
```

✅ **CORRECT**: Binary-only configuration (default behavior)
```toml
[package]
name = "dconv"
version = "0.1.0"
edition = "2024"

# No [lib] section - binary is implicit
# No [[bin]] section needed for src/main.rs
```

**Migration from Library to Binary**:

When converting an existing library crate to binary-only:

1. Delete `src/lib.rs`
2. Move all module declarations to `src/main.rs` as `mod <name>;`
3. Remove all `pub` keywords from module declarations (make private)
4. Update tests to use `use super::*;` instead of external crate paths
5. Remove any `[lib]` section from Cargo.toml
6. Verify build: `cargo build --release` should produce binary only
7. Verify tests: `cargo test` should still pass with private module access

**Verification Process**:
1. Check for absence of `src/lib.rs`
2. Verify Cargo.toml has no `[lib]` section
3. Confirm all modules are declared in src/main.rs or its children
4. Ensure no `pub` exports on modules (only `pub fn` for binary's internal use)
5. Run `cargo build --release` - should produce only binary target
6. Run `cargo test` - all tests should access private modules via `use super::*;`

**Classic Violation Example**:

A project with both src/lib.rs and src/main.rs, where lib.rs exports public modules:

```rust
// src/lib.rs (PROHIBITED)
pub mod cli;
pub mod core;

// Creates false impression of reusable library
// External consumers cannot actually use this as a library
// Adds unnecessary `pub` keywords throughout codebase
// Complicated test paths (need to import library crate)
```

This violates Principle XI because:
1. The project is a CLI tool, not a library - no external consumers exist
2. Maintaining public API surface creates unnecessary abstraction
3. Tests must use awkward library crate imports instead of private module access
4. The lib.rs file implies reusability that doesn't exist
5. Cargo builds both library and binary targets, wasting compilation time

**Correct Approach**: Delete src/lib.rs and make all modules private to the binary:
```rust
// src/main.rs
mod cli;
mod core;
mod encoding;
mod format;

fn main() -> ExitCode {
    cli::run()
}

// All modules are private to the binary
// Tests use `use super::*;` for private access
// Only binary target is compiled
// Clear project scope: CLI tool, not library
```

### XII. Standard Library Traits
**Rule**: Prefer implementing Rust's standard library traits over defining custom methods with equivalent functionality.

**Requirements**:
- When Rust's standard library provides a trait for a behavior, implement the std trait instead of creating a custom method
- Custom methods with names like `from_str`, `to_string`, `as_ref`, etc. MUST NOT be defined when std::str::FromStr, ToString, AsRef, etc. are applicable
- All types that parse from strings MUST implement `std::str::FromStr` trait
- All types that serialize to strings MUST consider implementing `std::fmt::Display` or `ToString` trait
- Error types MUST implement `std::error::Error` trait
- Types that can be converted SHOULD implement `std::convert::{From, Into, TryFrom, TryInto}` traits
- Implementation MUST follow trait method signatures exactly (no custom variants)
- If std trait provides insufficient functionality, justify deviation in code comments

**Rationale**: Rust's standard library traits enable interoperability with the ecosystem, reduce cognitive load through familiarity, and provide consistent APIs. Custom methods reinventing standard functionality create fragmentation and prevent types from working with generic algorithms and third-party libraries. Using std traits makes types more composable and idiomatic.

**Common Standard Library Traits**:
- **Parsing**: `std::str::FromStr` for parsing strings into types
- **Display**: `std::fmt::Display` (and `Debug`, `UpperExp`, etc.) for string representation
- **Conversion**: `std::convert::{From, Into, TryFrom, TryInto, AsRef, AsMut}` for type conversions
- **Errors**: `std::error::Error` for error types
- **Iteration**: `Iterator`, `IntoIterator`, `ExactSizeIterator`, etc. for collections
- **Collection access**: `Index`, `IndexMut`, `Deref`, `DerefMut` for container-like access
- **Default values**: `std::default::Default` for default construction
- **Comparison**: `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash` for comparisons

**Examples**:

❌ **INCORRECT**: Custom parsing method
```rust
pub enum FormatTag {
    Default,
    Sogou,
    Rime,
}

impl FormatTag {
    pub fn from_str(s: &str) -> anyhow::Result<Self> {  // ❌ Custom method
        match s.to_lowercase().as_str() {
            "default" => Ok(FormatTag::Default),
            "sogou" => Ok(FormatTag::Sogou),
            "rime" => Ok(FormatTag::Rime),
            _ => Err(anyhow::anyhow!("Unknown format: '{}'", s)),
        }
    }
}
```

This violates Principle XII because:
1. `std::str::FromStr` is the standard trait for parsing strings
2. Custom `from_str()` method prevents generic algorithms from working
3. Users familiar with Rust expect `FromStr` trait, not custom methods
4. Cannot use `parse()` method: `"sogou".parse::<FormatTag>()`

✅ **CORRECT**: Implement std::str::FromStr trait
```rust
pub enum FormatTag {
    Default,
    Sogou,
    Rime,
}

impl std::str::FromStr for FormatTag {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {  // ✅ Uses std trait
        match s.to_lowercase().as_str() {
            "default" => Ok(FormatTag::Default),
            "sogou" => Ok(FormatTag::Sogou),
            "rime" => Ok(FormatTag::Rime),
            _ => Err(anyhow::anyhow!("Unknown format: '{}'", s)),
        }
    }
}

// Now idiomatic Rust usage works:
let tag: FormatTag = "sogou".parse()?;  // ✅ Standard pattern
```

❌ **INCORRECT**: Custom conversion method
```rust
pub struct Table {
    entries: HashMap<String, Vec<Entry>>,
}

impl Table {
    pub fn to_yaml(&self) -> String { ... }  // ❌ Custom serialization
    pub fn from_yaml(s: &str) -> anyhow::Result<Self> { ... }  // ❌ Custom parsing
}
```

✅ **CORRECT**: Implement standard traits
```rust
impl std::fmt::Display for Table {  // ✅ Display trait for string representation
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Write YAML representation
        ...
    }
}

// Users can now use standard formatting:
println!("{}", table);  // ✅ Works via Display trait

// For parsing, use FromStr (as shown above)
let table: Table = yaml_str.parse()?;
```

**When Custom Methods ARE Acceptable**:
- Custom functionality not covered by std traits (e.g., specialized domain logic)
- Performance-critical code where trait abstraction adds measurable overhead
- Methods with semantics different from std traits (e.g., `validate()` vs `try_from()`)
- External API requirements that conflict with std trait signatures (document justification)

**Verification Process**:
1. Before defining a custom method, search Rust std documentation for applicable traits
2. Prioritize implementing std traits over custom methods
3. Use cargo-doc to check if types implement expected std traits
4. Audit existing custom methods for std trait equivalents
5. Replace custom methods with std trait implementations where applicable

**Classic Violation Example**:

FormatTag::from_str() defined as custom method instead of implementing std::str::FromStr:

```rust
impl FormatTag {
    pub fn from_str(s: &str) -> anyhow::Result<Self> { ... }  // ❌ Custom method
}
```

This violates Principle XII because:
1. `std::str::FromStr` is the standard Rust trait for string parsing
2. Users expect `"sogou".parse::<FormatTag>()` to work
3. Generic algorithms requiring `FromStr` cannot use FormatTag
4. Creates non-idiomatic API that doesn't follow Rust conventions

**Correct Approach**: Implement std::str::FromStr trait:
```rust
impl std::str::FromStr for FormatTag {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> { ... }  // ✅ Standard trait
}

// Now both patterns work:
let tag = "sogou".parse::<FormatTag>()?;
let tag = FormatTag::from_str("sogou")?;
```

### XIII. Professional Documentation Standards
**Rule**: Documentation and commit messages MUST NOT mention AI agents, automated tools, or implementation assistance.

**Requirements**:
- Commit messages MUST focus on WHAT changed and WHY, not WHO or HOW it was implemented
- User-facing documentation (README, guides, examples) MUST NOT reference AI tools or agents
- Code comments MUST explain technical reasoning, not implementation provenance
- Change descriptions MUST use active voice focusing on the work itself
- No attribution to AI assistants, code generation tools, or automated help systems
- Documentation assumes human authorship without explicitly stating it

**Rationale**: Professional documentation maintains focus on the work itself rather than the tools used to create it. Mentioning AI agents in commits or docs creates unnecessary noise, distracts from the actual changes, and can appear unprofessional. The value of code and documentation lies in its quality and correctness, not in how it was produced. This principle ensures all project communications remain focused on technical content and user value.

**Examples**:

❌ **INCORRECT**: Commit message mentioning AI
```
feat: add FormatTag parsing (Co-Authored-By: Claude AI)

Implemented FromStr trait for FormatTag enum to enable
idiomatic string parsing using .parse() method.
Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>
```

✅ **CORRECT**: Commit message focused on changes
```
feat: implement FromStr trait for FormatTag

Added std::str::FromStr implementation to enable idiomatic
string parsing. FormatTag can now be parsed using .parse()
method instead of custom from_str() function.

Changes:
- Replaced FormatTag::from_str() with impl std::str::FromStr
- Updated all call sites to use .parse::<FormatTag>()
- Removed custom parsing method in favor of standard trait
```

❌ **INCORRECT**: README mentioning AI assistance
```markdown
# dconv

This tool was built with assistance from Claude AI and
automated code generation. It converts between input
method formats using advanced AI-assisted development.
```

✅ **CORRECT**: README focused on functionality
```markdown
# dconv

A Unix-style input method code table converter that
transforms between different dictionary formats (Sogou,
Rime, and default YAML). Supports pipelining for workflow
automation and weight preservation across conversions.
```

❌ **INCORRECT**: Code comment mentioning AI
```rust
// This function was auto-generated by AI assistant
// and validated using automated testing tools
fn parse_format(input: &str) -> Format {
    // ...
}
```

✅ **CORRECT**: Code comment explaining technical logic
```rust
/// Parse format string into FormatTag enum
///
/// Supports case-insensitive parsing of format names:
/// - "default" → Default (YAML format)
/// - "sogou" → Sogou (2-column TSV)
/// - "rime" → Rime (2-3 column TSV with weights)
fn parse_format(input: &str) -> Format {
    // ...
}
```

**Verification Process**:
1. Review all commit messages for AI/automation references
2. Check README and user docs for tool attribution
3. Audit code comments for implementation provenance notes
4. Ensure changelogs focus on features, not assistance tools
5. Verify examples and guides don't reference AI workflows

**Classic Violation Example**:

A commit message that includes AI co-authorship:
```
fix: resolve encoding detection bug

Fixed issue where GBK files were misdetected as UTF-8.
Co-Authored-By: Claude AI <noreply@anthropic.com>
Generated with assistance from automated code tools
```

This violates Principle XIII because:
1. The commit message focuses on WHO helped rather than WHAT changed
2. AI attribution adds noise without technical value
3. Appears unprofessional to external contributors
4. Distracts from the actual bug fix and its impact

**Correct Approach**: Focus purely on technical changes:
```
fix: resolve encoding detection bug for GBK files

GBK files were incorrectly detected as UTF-8 due to
byte-order mark (BOM) validation precedence. Fixed by
prioritizing charset-specific detection over BOM checks.

Changes:
- Adjusted detect_encoding() to check charset heuristics first
- Added GBK-specific byte pattern matching
- Updated tests to cover GBK, Big5, and Shift-JIS cases

Fixes: #123
```

## Quality Standards

### Code Quality Requirements
- **Function Length**: Functions SHOULD fit within a single screen (~50 lines max)
- **Module Size**: Modules MUST be focused on a single responsibility; split when exceeding ~300 lines or handling multiple concerns
- **Cyclomatic Complexity**: Keep complexity low; deeply nested logic MUST be extracted into named functions
- **Code Smells**: Refactor duplication, long parameter lists, and unclear names immediately

### Testing Standards
- All code MUST be tested (test coverage expectations defined in project spec)
- Tests SHOULD be written alongside or before implementation (TDD approach)
- Integration tests required for module boundaries and public APIs

## Development Workflow

### Code Review Requirements
- All changes MUST comply with this constitution
- Reviewers MUST verify:
  - No unsafe code (unless explicitly approved)
  - Performance-conscious patterns (no unnecessary clones/collections)
  - External crates are justified and minimal
  - Functions and modules are appropriately sized
  - Code follows Rust idioms and formatting standards
  - All declared feature combinations are implemented (no partial support)
  - No trivial getter/setter methods on public fields (Principle IX)
  - No dead code or unused tests (Principle X)
  - No library target (src/lib.rs) - binary-only compilation (Principle XI)
  - Prefer Rust std traits over custom methods (Principle XII)
  - No AI agent attribution in commits or docs (Principle XIII)

### Compliance Verification
- All PRs MUST be checked for constitution compliance
- Non-compliant code MUST be refactored before merge
- Complexity and external dependencies require justification
- Use plan-template.md for runtime development guidance

## Governance

This constitution supersedes all other development practices and guidelines. In case of conflict between this constitution and other documents, the constitution takes precedence.

