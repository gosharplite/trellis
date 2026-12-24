# Spec Quality Checklist: The prompt on standard input

**Created Date**: 2026-12-24

**Feature Directory**: `specs/plans/004-the-prompt-on-standard-input`

**Spec Path**: `specs/plans/004-the-prompt-on-standard-input/spec.md`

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

- `/axb-clarify` was not entered. Issue #9 fixes what the round has to settle, and says what must hold for a prompt above the limit: the text must not be lost, and the operator must be told. No gap changes a story or an acceptance result.
- "Standard input", "arguments of the command" and "the list of processes" are named in the requirements. They are the subject of the item, not a choice of implementation: the item is about which of the two ways a prompt takes, and who can read it on the way.
- The limit of 1,048,576 bytes is not chosen here. It is what `tellme` reads, measured before this spec was written (`research.md`); the spec says what trellis does on each side of it.
- User Story 2 is not in the review that found the item. It follows from the measurement: above the limit `tellme` drops the rest of a prompt without a word, so sending a longer prompt would lose text silently.

## Ready Judgment

- [x] Ready to proceed to downstream planning
- [ ] High-impact requirement gaps still need filling first

**Note**: The spec has no `NEEDS CLARIFICATION` left.
