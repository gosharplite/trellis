# Spec Quality Checklist: The conversation screen and one background job that reports

**Created Date**: 2026-12-24

**Feature Directory**: `specs/plans/001-conversation-screen-and-reporting-job`

**Spec Path**: `specs/plans/001-conversation-screen-and-reporting-job/spec.md`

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

- `/axb-clarify` was not entered. The operator asked for the round to run without stopping, and issue #1 fixes the stories, the rules and the acceptance criteria. Choices the issue leaves open were made in this round, and each is listed in ADR 0001 for the operator to accept or change.
- How the agent is told about a cut-off Job while "nothing runs by itself" (issue #1, *Closing and starting again*): its Report waits until the operator's first prompt has been answered (FR-023).
- "Command line", "exit code", "folder" and "terminal" are the operator's surface of this product, not implementation details.

## Ready Judgment

- [x] Ready to proceed to downstream planning
- [ ] High-impact requirement gaps still need filling first

**Note**: The spec has no `NEEDS CLARIFICATION` left. The choices recorded in ADR 0001 are the residual risk.
