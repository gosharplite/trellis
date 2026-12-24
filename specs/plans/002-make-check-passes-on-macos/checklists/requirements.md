# Spec Quality Checklist: `make check` passes on macOS

**Created Date**: 2026-12-24

**Feature Directory**: `specs/plans/002-make-check-passes-on-macos`

**Spec Path**: `specs/plans/002-make-check-passes-on-macos/spec.md`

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

- `/axb-clarify` was not entered. The operator asked for the round to run without stopping, and issue #4 fixes the scope and what "done" means. No gap changes a story, a requirement or an acceptance result.
- The subject of this round is the gate, so "scenario", "check", "stand-in", "shell" and "symbolic link" are its surface, not implementation details. Which program or shell construct repairs a check is left to the research.
- User Story 2 is not in issue #4. It was found while the four failures were examined: on macOS the check of the time of `trellis bg` passed without a measurement. It is inside the round's goal — a green gate on macOS that means something — and is named here so that the operator sees the scope grew by it.
- SC-002 cannot be read on the Mac. Whether it is read in this round, and where, is recorded in `tasks.md`; it does not block planning.

## Ready Judgment

- [x] Ready to proceed to downstream planning
- [ ] High-impact requirement gaps still need filling first

**Note**: The spec has no `NEEDS CLARIFICATION` left.
