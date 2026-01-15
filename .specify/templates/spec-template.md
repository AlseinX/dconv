# Feature Specification: [FEATURE NAME]

**Feature Branch**: `[###-feature-name]`
**Created**: [DATE]
**Status**: Draft
**Input**: User description: "$ARGUMENTS"

**Note**: If this specification amends an existing one, document the original spec and changes below.

## Amendment History *(if amending existing spec)*

<!--
  CONSTITUTION COMPLIANCE: Principle VII requires preferring to amend the existing
  specification rather than creating new ones.
-->

- **Original Specification**: [Link to existing spec being amended, if applicable]
- **Amendment Date**: [DATE]
- **Changes Made**: [Summary of what was added/modified]
- **Rationale**: [Why the amendment was necessary vs creating a new spec]

## User Scenarios & Testing *(mandatory)*

<!--
  IMPORTANT: User stories should be PRIORITIZED as user journeys ordered by importance.
  Each user story/journey must be INDEPENDENTLY TESTABLE - meaning if you implement just ONE of them,
  you should still have a viable MVP (Minimum Viable Product) that delivers value.
  
  Assign priorities (P1, P2, P3, etc.) to each story, where P1 is the most critical.
  Think of each story as a standalone slice of functionality that can be:
  - Developed independently
  - Tested independently
  - Deployed independently
  - Demonstrated to users independently
-->

### User Story 1 - [Brief Title] (Priority: P1)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently - e.g., "Can be fully tested by [specific action] and delivers [specific value]"]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]
2. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

### User Story 2 - [Brief Title] (Priority: P2)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

### User Story 3 - [Brief Title] (Priority: P3)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

[Add more user stories as needed, each with an assigned priority]

### Edge Cases

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right edge cases.
-->

- What happens when [boundary condition]?
- How does system handle [error scenario]?

## Requirements *(mandatory)*

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.

  CONSTITUTION COMPLIANCE: Each requirement MUST be explicitly requested by the user.
  Do not add "helpful" features or behaviors beyond what was specified.
  If a behavior seems necessary as a dependency, prompt for clarification first.

  PRINCIPLE VIII COMPLIANCE: If your specification declares a function matrix or
  capability set (e.g., formats with read/write support, methods with various
  parameter combinations), ensure ALL combinations are either:
  a) Fully implemented as declared, or
  b) Explicitly excluded from scope before implementation begins

  Do NOT declare capabilities that will be partially implemented or marked as
  "unsupported" during implementation. Either implement everything or amend the
  spec to remove the infeasible combinations.
-->

### Functional Requirements

- **FR-001**: System MUST [specific capability, e.g., "allow users to create accounts"]
- **FR-002**: System MUST [specific capability, e.g., "validate email addresses"]
- **FR-003**: Users MUST be able to [key interaction, e.g., "reset their password"]
- **FR-004**: System MUST [data requirement, e.g., "persist user preferences"]
- **FR-005**: System MUST [behavior, e.g., "log all security events"]

*Example of marking unclear requirements:*

- **FR-006**: System MUST authenticate users via [NEEDS CLARIFICATION: auth method not specified - email/password, SSO, OAuth?]
- **FR-007**: System MUST retain user data for [NEEDS CLARIFICATION: retention period not specified]

*Example of function matrix declaration (Principle VIII):*

If declaring format support with capabilities (read/write, weights, multi-value):
- **FR-XXX**: Each format implementation MUST support both reading and writing
- **FR-XXX**: Format MUST declare support for weights via `supports_weights()` method
- **FR-XXX**: Format MUST declare support for multiple values via `supports_multiple_values()` method

This creates a function matrix where every format must implement all declared capabilities.
Partial implementations are prohibited by Principle VIII.

### Key Entities *(include if feature involves data)*

<!--
  NOTE: Per Principle IX (Encapsulation), when defining entities:
  - Avoid specifying getter/setter methods for public fields
  - Use direct field access (e.g., entity.field) for public attributes
  - For computed/derived values, specify methods rather than field accessors
  - Keep entities as data structures with public fields, not objects with encapsulation

  NOTE: Per Principle X (Dead Code Elimination), when defining entities:
  - Only specify entities that will be used directly or indirectly from main.rs
  - If an entity is removed, ensure its tests are also removed in same change
  - Avoid "commenting out" entity definitions - delete them instead
  - Use feature flags (#[cfg(feature = "...")]) for conditional entities

  NOTE: Per Principle XI (Binary-Only Target), when defining entities:
  - All entities are private to the binary crate (no src/lib.rs)
  - No public API surface for external reuse
  - Entities defined in src/main.rs module tree with private `mod` declarations
  - Testing uses `use super::*;` to access private entities
  - Cargo.toml has no [lib] section

  NOTE: Per Principle XII (Standard Library Traits), when defining entities:
  - Prefer implementing std traits (FromStr, Display, From, etc.) over custom methods
  - Types that parse from strings MUST implement std::str::FromStr instead of custom from_str() method
  - Types that convert to strings MUST implement std::fmt::Display instead of custom to_string() method
  - Use standard conversion traits (AsRef, Into, etc.) instead of custom conversion methods

  NOTE: Per Principle XIII (Professional Documentation Standards), when documenting entities:
  - Code comments MUST explain technical reasoning, not implementation provenance
  - Documentation MUST NOT mention AI agents, automated tools, or implementation assistance
  - Focus on WHAT the code does and WHY, not HOW it was created
  - User-facing docs assume human authorship without explicitly stating it
-->

- **[Entity 1]**: [What it represents, key attributes without implementation]
- **[Entity 2]**: [What it represents, relationships to other entities]

## Success Criteria *(mandatory)*

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

- **SC-001**: [Measurable metric, e.g., "Users can complete account creation in under 2 minutes"]
- **SC-002**: [Measurable metric, e.g., "System handles 1000 concurrent users without degradation"]
- **SC-003**: [User satisfaction metric, e.g., "90% of users successfully complete primary task on first attempt"]
- **SC-004**: [Business metric, e.g., "Reduce support tickets related to [X] by 50%"]
