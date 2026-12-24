# System Analysis Plan

## Project Structure

### Document Structure (this feature)

```text
specs/plans/003-a-gate-that-can-be-believed/
├── spec.md
├── checklists/requirements.md
├── truth-delta.md
├── features/acceptance/*.feature
├── research.md
├── plan.md
└── tasks.md
```

There is no `ui/`: no screen, key or notice changes, so `/axb-ui-plan` was not run.

**Truth this feature maintains**: `specs/truth/techstack.md` -> `Testing & Verification`, one row (`/axb-technical-research`); two rows of `specs/truth/features/cli/lifecycle/dsl.md` (`/axb-dsl-refine`). No feature file changes (FR-006).

### Source Structure (repository root)

```text
src/process.rs                  # only its unit test `a_turn_that_writes_without_end_waits_for_the_screen`; no line of the program
tests/bdd/steps_lifecycle.rs    # the Given `a turn is running that prints without end` waits for the number
```

**Structure Decision**: unchanged. The unit test lives beside the code it tests, so one file under `src/` changes; what trellis does is not touched.

## Analysis Process Planning

### System Interface Inventory

This requirement's inventory finds `1` system interface.

1. `Command line, turns and jobs`
   - Endpoint type: CLI
   - Main interfaces: the check of the end of trellis while a turn prints without end, and the unit test of a turn that writes faster than the screen shows — as they wait, not what they claim
   - Requirement basis: FR-001 to FR-006; EC-001, EC-002
   - Delegation: Taken over by: `/axb-dsl-refine`

The unit test has no DSL row; its claim is pinned in `tasks.md` as a witness.

### Analysis Process Arrangement

#### Wave 1

- Parallel analysis interfaces:
  - `Command line, turns and jobs`
- Analysis focus:
  - which DSL rows leave unsaid what the repaired step now waits for, and what the counting step has always asked for
- Arrangement rationale: one interface, one wave.
- Delegation order:
  - 1. Hand off to `/axb-dsl-refine`

`/axb-api-plan` is skipped: there is no API surface. `/axb-data-plan` is skipped: nothing is kept differently.
