# Tasks: Unix-style Input Method Code Table Converter

**Input**: Design documents from `/specs/001-input-method-converter/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/cli-commands.md

**Tests**: Per constitution requirement "All code MUST be tested", comprehensive tests are included for each user story.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: Which user story this task belongs to (e.g., US1, US2, US3)
- Include exact file paths in descriptions

## Path Conventions

- **Single project**: `src/`, `tests/` at repository root
- Paths follow the structure defined in plan.md

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Project initialization and basic structure

- [x] T001 Initialize Rust project with cargo in repository root
- [x] T002 Add dependencies to Cargo.toml: charset_normalizer_rs, encoding_rs, hashbrown, serde, bincode, serde_yaml, clap, csv, anyhow
- [x] T003 [P] Create directory structure: src/{cli,core,format,encoding}, tests/{integration,unit}
- [x] T004 [P] Create module files: src/cli/mod.rs, src/core/mod.rs, src/format/mod.rs, src/encoding/mod.rs
- [x] T005 [P] Create test module files: tests/integration/mod.rs, tests/unit/mod.rs
- [x] T006 [P] Configure rustfmt and basic clippy lints in Cargo.toml

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure that MUST be complete before ANY user story can be implemented

**⚠️ CRITICAL**: No user story work can begin until this phase is complete

- [x] T007 Create Entry type in src/core/entry.rs with value and optional weight fields
- [x] T008 Implement Entry validation (no empty strings, no newlines) in src/core/entry.rs
- [x] T009 Implement Entry::new() constructor with Result return in src/core/entry.rs
- [x] T010 Create Table type alias in src/core/table.rs using hashbrown::HashMap<String, Vec<Entry>>
- [x] T011 Create FormatTag enum in src/format/registry.rs with Default, Sogou, Rime variants
- [x] T012 Implement FormatTag::from_str() for case-insensitive parsing in src/format/registry.rs
- [x] T013 Define Format trait in src/format/mod.rs with name(), supports_weights(), supports_multiple_values(), read(), write() methods
- [x] T014 Create FormatRegistry struct in src/format/registry.rs with HashMap<FormatTag, Box<dyn Format>>
- [x] T015 Implement FormatRegistry::new() with all format registrations in src/format/registry.rs
- [x] T016 Implement FormatRegistry::get() to retrieve format by tag in src/format/registry.rs
- [x] T017 Implement FormatRegistry::from_str() to parse format string in src/format/registry.rs
- [x] T018 Create Error enum in src/core/mod.rs with InvalidEntry, EncodingError, FormatError, IoError variants
- [x] T019 Implement error context chain with anyhow::Result in src/core/mod.rs
- [x] T020 Create encoding detection wrapper in src/encoding/detect.rs using charset_normalizer_rs
- [x] T021 Create encoding conversion wrapper in src/encoding/convert.rs using encoding_rs
- [x] T021a Implement auto-detection logic with explicit failure in src/encoding/detect.rs (per FR-006: fail with error if detection cannot determine encoding)
- [x] T022 Implement stdin/stdout piped detection logic in src/cli/io.rs
- [x] T023 Implement bincode serialization for Table in src/core/table.rs (serialize_table())
- [x] T024 Implement deduplication logic in src/core/merge.rs (merge_tables() with weight-based comparison; if weights equal, keep first occurrence in merge sequence per FR-019)
- [x] T025 Implement rendering logic in src/core/merge.rs (render_entries() sorting by weight)
- [x] T026 Implement flattening logic in src/core/merge.rs (flatten_entries() for multi-value expansion)

**Checkpoint**: Foundation ready - user story implementation can now begin in parallel

---

## Phase 3: User Story 1 - Convert Sogou Format (Priority: P1) 🎯 MVP

**Goal**: Enable conversion from Sogou TSV format to default YAML format

**Independent Test**: Convert a Sogou TSV file to default YAML format and verify output contains all codes with values correctly mapped

### Implementation for User Story 1

- [x] T027 [P] [US1] Create SogouFormat struct in src/format/sogou.rs implementing Format trait
- [x] T028 [P] [US1] Implement SogouFormat::name() returning "sogou" in src/format/sogou.rs
- [x] T029 [P] [US1] Implement SogouFormat::supports_weights() returning false in src/format/sogou.rs
- [x] T030 [P] [US1] Implement SogouFormat::supports_multiple_values() returning false in src/format/sogou.rs
- [x] T031 [US1] Implement SogouFormat::read() parsing 2-column TSV (value, code) in src/format/sogou.rs
- [x] T032 [US1] Register SogouFormat in FormatRegistry::new() in src/format/registry.rs
- [x] T033 [US1] Create DefaultFormat struct in src/format/default.rs implementing Format trait
- [x] T034 [P] [US1] Implement DefaultFormat::name() returning "default" in src/format/default.rs
- [x] T035 [P] [US1] Implement DefaultFormat::supports_weights() returning true in src/format/default.rs
- [x] T036 [P] [US1] Implement DefaultFormat::supports_multiple_values() returning true in src/format/default.rs
- [x] T037 [US1] Implement DefaultFormat::write() generating YAML with codes as property names in src/format/default.rs
- [x] T038 [US1] Register DefaultFormat in FormatRegistry::new() in src/format/registry.rs
- [x] T039 [US1] Implement CLI args parsing with clap in src/cli/args.rs (input/output modes, -e, -f flags)
- [x] T040 [US1] Implement input mode orchestration in src/cli/mod.rs (read files, merge, serialize to stdout)
- [x] T041 [US1] Implement output mode orchestration in src/cli/mod.rs (deserialize from stdin, format-specific write)
- [x] T042 [US1] Create main.rs entry point calling CLI orchestration based on args
- [x] T042a [US1] Test Sogou to Default conversion in tests/workflow_tests.rs
- [x] T042b [US1] Test duplicate code handling in Sogou format (covered by test_merge_tables_duplicate_value_higher_weight in src/core/merge.rs)
- [x] T042c [US1] Test empty Sogou file output in tests/workflow_tests.rs

**Checkpoint**: At this point, User Story 1 should be fully functional - can convert Sogou TSV to YAML

---

## Phase 4: User Story 2 - Convert Rime Format with Weights (Priority: P2)

**Goal**: Extend conversion to support Rime TSV format with optional weight column

**Independent Test**: Convert a Rime TSV file with weights to default YAML format and verify weights are preserved as YAML tags

### Implementation for User Story 2

- [x] T043 [P] [US2] Create RimeFormat struct in src/format/rime.rs implementing Format trait
- [x] T044 [P] [US2] Implement RimeFormat::name() returning "rime" in src/format/rime.rs
- [x] T045 [P] [US2] Implement RimeFormat::supports_weights() returning true in src/format/rime.rs
- [x] T046 [P] [US2] Implement RimeFormat::supports_multiple_values() returning false in src/format/rime.rs
- [x] T047 [US2] Implement RimeFormat::read() parsing 2-3 column TSV (value, code, optional weight) in src/format/rime.rs
- [x] T048 [US2] Parse weight column as u64, treat missing column as None in src/format/rime.rs
- [x] T049 [US2] Update DefaultFormat::write() to serialize weights as YAML tags in src/format/default.rs
- [x] T050 [US2] Register RimeFormat in FormatRegistry::new() in src/format/registry.rs
- [x] T051 [US2] Update CLI args parsing to validate format argument in src/cli/args.rs
- [x] T051a [US2] Test Rime weight preservation in tests/workflow_tests.rs
- [x] T051b [US2] Test mixed weighted/unweighted entries (covered by existing merge tests in src/core/merge.rs)
- [x] T051c [US2] Test weight sorting order (covered by test_render_entries_sorting in src/core/merge.rs)

**Checkpoint**: At this point, User Stories 1 AND 2 should both work independently

---

## Phase 5: User Story 3 - Merge Multiple Dictionary Files (Priority: P3)

**Goal**: Enable workflow automation through piping - chain multiple invocations to accumulate data from multiple sources

**Independent Test**: Pipe multiple tool invocations reading different files and verify final output contains all codes and values with deduplication

### Implementation for User Story 3

- [x] T052 [US3] Update input mode orchestration to read from stdin when piped in src/cli/mod.rs
- [x] T053 [US3] Update input mode orchestration to deserialize Table from stdin before processing in src/cli/mod.rs
- [x] T054 [US3] Update output mode orchestration to read from stdin when piped in src/cli/mod.rs
- [x] T055 [US3] Update output mode orchestration to deserialize Table from stdin before writing in src/cli/mod.rs
- [x] T056 [US3] Integrate merge_tables() into input mode flow in src/cli/mod.rs
- [x] T057 [US3] Test piped workflow with multiple Sogou files in tests/integration/workflow_tests.rs
- [x] T058 [US3] Test piped workflow with multiple Rime files in tests/integration/workflow_tests.rs
- [x] T059 [US3] Test deduplication behavior with overlapping codes in tests/integration/workflow_tests.rs

**Checkpoint**: At this point, User Stories 1, 2, AND 3 should all work independently

---

## Phase 6: User Story 4 - Convert Default to Rime Format (Priority: P4)

**Goal**: Complete bidirectional conversion - convert YAML back to Rime TSV with flattening

**Independent Test**: Convert default YAML file with multiple weighted values to Rime TSV and verify output is flattened with weights in column 3

### Implementation for User Story 4

- [x] T060 [P] [US4] Implement RimeFormat::write() writing 2-3 column TSV in src/format/rime.rs
- [x] T061 [US4] Implement flattening logic for multi-value entries in src/format/rime.rs
- [x] T062 [US4] Sort entries by weight before flattening (highest first, unweighted last) in src/format/rime.rs
- [x] T063 [US4] Omit weight column for unweighted entries in src/format/rime.rs
- [x] T063a [US4] Implement SogouFormat::write() generating 2-column TSV in src/format/sogou.rs
- [x] T063b [US4] Implement rendering logic for Sogou output (sort by weight, flatten multiple values) in src/format/sogou.rs
- [x] T064 [US4] Update DefaultFormat::read() to parse YAML with weight tags in src/format/default.rs
- [x] T065 [US4] Parse single values as direct strings, arrays as multiple entries in src/format/default.rs
- [x] T066 [US4] Register DefaultFormat and RimeFormat bidirectional support in src/format/registry.rs
- [x] T066a [US4] Test Default to Rime conversion with flattening in tests/workflow_tests.rs
- [x] T066b [US4] Test weight-based flattening order (covered by test_flatten_entries in src/core/merge.rs)
- [x] T066c [US4] Test YAML validity with standard parser in tests/workflow_tests.rs
- [x] T066d [US4] Test TSV validity with standard parser in tests/workflow_tests.rs

**Checkpoint**: All user stories should now be independently functional, including full bidirectional conversion support for all formats (satisfying FR-016)

---

## Phase 7: Polish & Cross-Cutting Concerns

**Purpose**: Improvements that affect multiple user stories

- [x] T067 [P] Fail explicitly when encoding detection fails in src/encoding/detect.rs (no silent fallback per Principle I)
- [x] T068 [P] Add file existence and readability checks in src/cli/mod.rs
- [x] T069 [P] Add clear error messages for missing files in src/cli/mod.rs
- [x] T070 [P] Add clear error messages for invalid encoding in src/cli/mod.rs
- [x] T071 [P] Add clear error messages for invalid format in src/cli/mod.rs
- [x] T072 [P] Add clear error messages for parse errors with line numbers in src/format/mod.rs
- [x] T073 Ensure all errors write to stderr in src/cli/mod.rs
- [x] T074 Verify tool is silent on success (no stdout except table data) in src/cli/mod.rs
- [x] T075 [P] Verify exit code 0 on success, 1 on error in src/main.rs
- [x] T077 Code cleanup - verify functions <50 lines, modules <300 lines across all files
- [x] T078 Performance review - remove unnecessary clones, collections, string conversions
- [x] T079 Safety audit - verify no unsafe code blocks exist anywhere in codebase
- [x] T080 Dependency review - verify all external crates are justified vs std library
- [x] T081 Add version option to CLI in src/cli/args.rs
- [x] T082 Add help option to CLI in src/cli/args.rs
- [x] T083 Run and validate quickstart.md examples
- [x] T084 [P] Add memory profiling test to verify SC-010 (memory proportional to table size) in tests/workflow_tests.rs
- [x] T085 [P] Add performance benchmark tests for SC-001, SC-002, SC-003 in tests/workflow_tests.rs

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies - can start immediately
- **Foundational (Phase 2)**: Depends on Setup completion - BLOCKS all user stories
- **User Stories (Phase 3-6)**: All depend on Foundational phase completion
  - User stories can proceed sequentially in priority order (P1 → P2 → P3 → P4)
  - User story 3 (piping) requires user stories 1 or 2 to be useful
  - User story 4 (bidirectional) requires user story 2 (Rime format) or 1 (Default format)
- **Polish (Phase 7)**: Depends on all desired user stories being complete

### User Story Dependencies

- **User Story 1 (P1)**: Can start after Foundational (Phase 2) - No dependencies on other stories
- **User Story 2 (P2)**: Can start after Foundational (Phase 2) - Independent of US1
- **User Story 3 (P3)**: Depends on US1 or US2 for meaningful testing (needs format implementations)
- **User Story 4 (P4)**: Depends on US2 (Rime format) and US1 (Default format)

### Within Each User Story

- Core types before format implementations
- Format read operations before format write operations
- Format implementations before CLI orchestration
- CLI orchestration before main entry point

### Parallel Opportunities

- All Setup tasks marked [P] (T003, T004, T005, T006) can run in parallel
- All format struct creation tasks marked [P] can run in parallel (within each story)
- Error message improvements marked [P] (T068-T072) can run in parallel

---

## Parallel Example: User Story 1

```bash
# Launch format struct creation in parallel:
Task T027: "Create SogouFormat struct in src/format/sogou.rs"
Task T033: "Create DefaultFormat struct in src/format/default.rs"

# Both formats can be developed independently until integration in CLI orchestration
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational (CRITICAL - blocks all stories)
3. Complete Phase 3: User Story 1 (Sogou to Default conversion)
4. **STOP and VALIDATE**: Test User Story 1 independently with `dconv -f sogou input.txt | dconv -o output.yaml`
5. Deploy/demo if ready

### Incremental Delivery

1. Complete Setup + Foundational → Foundation ready
2. Add User Story 1 → Test independently → Deploy/Demo (MVP: Sogou to YAML conversion)
3. Add User Story 2 → Test independently → Deploy/Demo (Rime to YAML with weights)
4. Add User Story 3 → Test independently → Deploy/Demo (Piping and merging workflows)
5. Add User Story 4 → Test independently → Deploy/Demo (Full bidirectional conversion)
6. Each story adds value without breaking previous stories

### Feature Summary by Phase

- **Phase 3 (P1)**: Sogou TSV → YAML conversion (core MVP)
- **Phase 4 (P2)**: Rime TSV → YAML conversion with weight preservation
- **Phase 5 (P3)**: Piping support for workflow automation
- **Phase 6 (P4)**: YAML → Rime TSV conversion (completes bidirectional support)

---

## Notes

- [P] tasks = different files, no dependencies on incomplete tasks
- [Story] label maps task to specific user story for traceability
- Each user story should be independently completable and testable
- Commit after each task or logical group
- Stop at any checkpoint to validate story independently
- Avoid: vague tasks, same file conflicts, cross-story dependencies that break independence
