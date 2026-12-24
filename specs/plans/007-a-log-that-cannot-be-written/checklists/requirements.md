# Spec Quality Checklist: A job's log that cannot be written

**Created Date**: 2026-12-25

**Feature Directory**: `specs/plans/007-a-log-that-cannot-be-written`

**Spec Path**: `specs/plans/007-a-log-that-cannot-be-written/spec.md`

## How to Use

- Check each item against the current `spec.md` content.
- If an item fails, add the concrete gap and fix direction in "Issues & Fix Log".
- If `NEEDS CLARIFICATION` remains, explicitly state whether it blocks downstream planning.

## Content Completeness

- [x] All required sections are complete
- [x] The feature topic, scope, and main flows are clearly expressed
- [x] No implementation technologies, frameworks, or code details are written as requirements
- [x] Edge cases cover the main high-risk scenarios
- [x] Key entities and success criteria are filled in, or explicitly explained as not applicable

## User Stories & Requirement Attribution

- [x] User stories are ordered by business value and delivery order
- [x] Every user story can be independently verified
- [x] Every user story includes acceptance scenarios
- [x] FR / NFR attributable to a single story hang directly under that story
- [x] Global requirements keep only cross-story or un-attributable entries
- [x] Formal requirements are not duplicated between the story area and the global requirements area

## Gaps & Clarify Strategy

- [x] Only high-impact gaps escalate to `/axb-clarify`
- [x] This round's clarify question count is kept to 1 to 3 questions
- [x] Low-risk undecided details are disclosed via `NEEDS CLARIFICATION` or assumptions
- [x] Remaining `NEEDS CLARIFICATION` items are marked whether they block downstream planning

## Verifiability & Success Criteria

- [x] Acceptance scenarios suffice to verify the main success paths
- [x] Success criteria are measurable, verifiable, and technology-neutral
- [x] All normative items (FR / NFR / SC / EC) are annotated with a Verification Intent
- [x] Assumptions express only premises and boundaries, without smuggling in new requirements
- [x] Requirements, edge cases, key entities, and success criteria are consistent with each other

## Issues & Fix Log

- **`/axb-clarify` was not entered.** The operator asked for the round to run without stopping. Issue #13 leaves three questions to the round: how the false mark is prevented, how long a Report may be held back, and what it says when the reason is not known. None changes a story, its acceptance or an earlier decision of the operator. The first is a matter of research; the other two are FR-008 and FR-004. The only number that somebody might want differently, the 10 seconds of FR-008, is named under *Assumptions* as this round's choice.
- "The log" and "the mark" are named in the requirements. They are the subject of the issue, not a choice of implementation.
- **Added while the research of this round was measured** (PM step): acceptance scenario 3 of User Story 2, and the first half of FR-005. When the copying process itself dies, a Job that prints more than a pipe holds stood still for ever. Issue #13 names only that the end of that process is noticed by nobody (F8); this is what follows from it.
- FR-002 has no scenario: it is about which of two processes comes first, and a check that waits for a chance of 7 in 1,200 says nothing when it is green. It is pinned by a unit test, and counted by hand.

## Ready Judgment

- [x] Ready to proceed to downstream planning
- [ ] High-impact requirement gaps still need filling first

**Note**: The spec has no `NEEDS CLARIFICATION` left.
