# Spec Quality Checklist: A job cannot wipe its own log

**Created Date**: 2026-12-24

**Feature Directory**: `specs/plans/006-a-job-cannot-wipe-its-own-log`

**Spec Path**: `specs/plans/006-a-job-cannot-wipe-its-own-log/spec.md`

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

- **`/axb-clarify` was entered, with one question.** Giving a job a pipe instead of the file changes what happens after trellis is killed: copied by trellis itself, a job is ended by the system at its next write, and that output is lost — measured before the question was put. ADR 0001, accepted by the operator, says a trellis that is killed ends nothing. The operator was asked how a job's output is to be copied and chose: by a process of its own that outlives a killed trellis ("Separate copier"). User Story 2 is that decision.
- The failure of the item could be seen on the Mac only in one of its forms. `> /dev/stderr` empties the file on Linux; on macOS the same line does not, so there the three scenarios of that kind pass before and after. A job that cuts its standard output to nothing loses its earlier output on both systems, and that one was seen to fail on the Mac before the repair.
- "Standard output", "standard error" and "by its name" are named in the requirements. They are the subject of the item, not a choice of implementation.

- **Added after the review of pull request #12** (PM step): FR-007 and FR-008, and the corrected assumption about a log that cannot be written. The review on Linux showed two things the round had made worse than before: a trellis whose program file was replaced could start no job any more, and a log that could not be written was no longer visible in the job's exit code. The operator chose to repair both in this round.

## Ready Judgment

- [x] Ready to proceed to downstream planning
- [ ] High-impact requirement gaps still need filling first

**Note**: The spec has no `NEEDS CLARIFICATION` left.
