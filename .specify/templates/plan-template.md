# Implementation Plan: [FEATURE]

**Branch**: `[###-feature-name]` | **Date**: [DATE] | **Spec**: [link]
**Input**: Feature specification from `/specs/[###-feature-name]/spec.md`

**Note**: This template is filled in by the `/speckit.plan` command. See `.specify/templates/commands/plan.md` for the execution workflow.

## Summary

[Extract from feature spec: primary requirement + technical approach from research]

## Technical Context

<!--
  ACTION REQUIRED: Replace the content in this section with the technical details
  for the project. The structure here is presented in advisory capacity to guide
  the iteration process.
-->

**Language/Version**: [e.g., Python 3.11, Swift 5.9, Rust 1.75 or NEEDS CLARIFICATION]  
**Primary Dependencies**: [e.g., FastAPI, UIKit, LLVM or NEEDS CLARIFICATION]  
**Storage**: [if applicable, e.g., PostgreSQL, CoreData, files or N/A]  
**Testing**: [e.g., pytest, XCTest, cargo test or NEEDS CLARIFICATION]  
**Target Platform**: [e.g., Linux server, iOS 15+, WASM or NEEDS CLARIFICATION]
**Project Type**: [single/web/mobile - determines source structure]  
**Performance Goals**: [domain-specific, e.g., 1000 req/s, 10k lines/sec, 60 fps or NEEDS CLARIFICATION]  
**Constraints**: [domain-specific, e.g., <200ms p95, <100MB memory, offline-capable or NEEDS CLARIFICATION]  
**Scale/Scope**: [domain-specific, e.g., 10k users, 1M LOC, 50 screens or NEEDS CLARIFICATION]

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

**Required Compliance Gates**:

- [ ] **Explicit Behavior**: All features are explicitly requested - no autonomous additions
- [ ] **Performance Consciousness**: No unnecessary clones, collections, or string conversions in design
- [ ] **Std Library Preference**: External crates justified - std library used where available
- [ ] **Rust Alignment**: Code follows Rust API guidelines, idiomatic patterns, and uses latest stable Rust edition
- [ ] **Memory Safety**: No unsafe code - all implementations use safe Rust
- [ ] **Code Organization**: Functions decomposed (<50 lines), modules focused (<300 lines)
- [ ] **Specification Management**: Existing specification amended rather than creating new one (unless explicitly commanded)
- [ ] **Function Matrix Completeness**: All declared feature combinations are fully implemented - no partial or "unsupported" implementations
- [ ] **Encapsulation**: No trivial getter/setter methods on public fields - use direct field access or meaningful methods
- [ ] **Dead Code Elimination**: All code reachable from main.rs - no unused functions, modules, or tests
- [ ] **Binary-Only Target**: No library target (src/lib.rs) - all modules private to binary crate
- [ ] **Standard Library Traits**: Prefer Rust std traits (FromStr, Display, etc.) over custom methods with equivalent functionality
- [ ] **Professional Documentation**: No AI agent attribution in commits, docs, or code comments

**Documentation Required for Any Violations**:
- Why this violation is necessary
- What safer/performant alternatives were considered
- Why those alternatives were insufficient

## Project Structure

### Documentation (this feature)

```text
specs/[###-feature]/
├── plan.md              # This file (/speckit.plan command output)
├── research.md          # Phase 0 output (/speckit.plan command)
├── data-model.md        # Phase 1 output (/speckit.plan command)
├── quickstart.md        # Phase 1 output (/speckit.plan command)
├── contracts/           # Phase 1 output (/speckit.plan command)
└── tasks.md             # Phase 2 output (/speckit.tasks command - NOT created by /speckit.plan)
```

### Source Code (repository root)
<!--
  ACTION REQUIRED: Replace the placeholder tree below with the concrete layout
  for this feature. Delete unused options and expand the chosen structure with
  real paths (e.g., apps/admin, packages/something). The delivered plan must
  not include Option labels.
-->

```text
# [REMOVE IF UNUSED] Option 1: Single project (DEFAULT)
src/
├── models/
├── services/
├── cli/
└── lib/

tests/
├── contract/
├── integration/
└── unit/

# [REMOVE IF UNUSED] Option 2: Web application (when "frontend" + "backend" detected)
backend/
├── src/
│   ├── models/
│   ├── services/
│   └── api/
└── tests/

frontend/
├── src/
│   ├── components/
│   ├── pages/
│   └── services/
└── tests/

# [REMOVE IF UNUSED] Option 3: Mobile + API (when "iOS/Android" detected)
api/
└── [same as backend above]

ios/ or android/
└── [platform-specific structure: feature modules, UI flows, platform tests]
```

**Structure Decision**: [Document the selected structure and reference the real
directories captured above]

## Complexity Tracking

> **Fill ONLY if Constitution Check has violations that must be justified**

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|-------------------------------------|
| [e.g., 4th project] | [current need] | [why 3 projects insufficient] |
| [e.g., Repository pattern] | [specific problem] | [why direct DB access insufficient] |

## Encapsulation Checklist

> **Use this checklist to verify Principle IX compliance during API design**

**For Each Public Struct**:

- [ ] Public fields use `pub` modifier appropriately (intended for direct access)
- [ ] No trivial getter methods (e.g., `get_field()`) that just return public fields
- [ ] No trivial setter methods (e.g., `set_field()`) that just set public fields
- [ ] Methods compute derived values or perform validation (not just field access)
- [ ] Internal state is either:
  - Public with direct access (`struct.field` idiomatic), OR
  - Private with meaningful methods that hide implementation details

**Examples**:

✅ **Correct**: Public fields with direct access
```rust
pub struct Entry {
    pub value: String,
    pub weight: Option<u64>,
}
```

✅ **Correct**: Private fields with meaningful methods
```rust
pub struct Table {
    entries: HashMap<String, Vec<Entry>>,  // Private
}

impl Table {
    pub fn entry_count(&self) -> usize {  // Computes derived value
        self.entries.len()
    }
}
```

❌ **Incorrect**: Trivial getter on public field
```rust
pub struct Entry {
    pub value: String,
}

impl Entry {
    pub fn get_value(&self) -> &String { &self.value }  // Violates Principle IX
}
```

❌ **Incorrect**: Trivial setter on public field
```rust
impl Entry {
    pub fn set_value(&mut self, value: String) { self.value = value }  // Violates Principle IX
}
```
