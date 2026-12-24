# Spec Quality Checklist: A terminal that stops reading

**Created Date**: 2026-12-24

**Feature Directory**: `specs/plans/005-a-terminal-that-stops-reading`

**Spec Path**: `specs/plans/005-a-terminal-that-stops-reading/spec.md`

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

- `/axb-clarify` was not entered. Issue #9 names three questions the round has to settle; each has one answer that loses nothing, and the spec takes that one: every line is shown, however long the terminal does not read (not "shown, or said to be left out"); trellis goes on with everything that needs no screen; a turn is held back for as long as the terminal does not read. They are stated as requirements and as assumptions, for the operator to change.
- The failure was seen again on today's program before this spec was written, on the Mac: 261 of 600 lines shown. The numbers in the stories are that measurement.
- "The place where it takes keys, signals …" (FR-006) names a part of the program. It is the subject of the item: the review found that this one place waits for the terminal.
- User Story 3 is not in the review. It follows from story 2: once nothing waits for the terminal, something else has to hold a turn back.

- **Added after the review of pull request #11** (PM step): acceptance scenario 4 of User Story 1, FR-009 and SC-005, and the words "however slowly it reads" in FR-001. The review on Linux showed that FR-001 as first delivered did not hold for a terminal that reads slowly: the limit for what a turn left behind ran out over the turn's own lines. The operator chose to repair it in this round.

## Ready Judgment

- [x] Ready to proceed to downstream planning
- [ ] High-impact requirement gaps still need filling first

**Note**: The spec has no `NEEDS CLARIFICATION` left.
