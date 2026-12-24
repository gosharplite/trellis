# System Analysis Plan

## Project Structure

### Document Structure (this feature)

```text
specs/plans/002-make-check-passes-on-macos/
├── spec.md
├── checklists/requirements.md
├── truth-delta.md
├── features/acceptance/*.feature
├── research.md
├── plan.md
└── tasks.md
```

There is no `ui/`: no screen, key or notice changes, so `/axb-ui-plan` was not run.

**Truth this feature maintains**: `specs/truth/techstack.md` -> `Testing & Verification` (`/axb-technical-research`); three rows of `specs/truth/features/cli/jobs/dsl.md` (`/axb-dsl-refine`). No feature file changes (FR-008). `specs/truth/data/` and `specs/truth/contracts/` are not touched.

### Source Structure (repository root)

```text
src/                       # not touched
tests/
├── bdd.rs                 # the runner; first asks whether it was called as the stand-ins' helper
├── bdd/harness.rs         # the helper (`detach`, `now`); `STANDIN_HELPER` in the environment of the checks
├── bdd/steps_conversation.rs   # the process left behind is started through the helper
├── bdd/steps_jobs.rs      # the folder by its resolved path; a time of 0 fails
└── support/
    ├── tellme             # the time; the record of turns
    └── job                # gives its helper processes up
README.md                  # the systems the gate passes on
```

**Structure Decision**: unchanged — one crate, one binary. The helper lives in the test program because it serves the stand-ins only; the product gets nothing new.

## Analysis Process Planning

### System Interface Inventory

This requirement's inventory finds `1` system interface.

1. `Command line, turns and jobs`
   - Endpoint type: CLI
   - Main interfaces: the checks of `trellis bg`, of a turn's end and of a start after a kill — as they are carried out, not what they claim
   - Requirement basis: FR-001 to FR-006, FR-008; EC-001 to EC-005; NFR-001
   - Delegation: Taken over by: `/axb-dsl-refine`

The conversation screen and the kept state, the other two interfaces of round 001, are not part of this requirement: nothing is shown differently and nothing is kept differently. FR-007 is a line of the README and belongs to no interface; it is a task of the delivery.

### Analysis Process Arrangement

#### Wave 1

- Parallel analysis interfaces:
  - `Command line, turns and jobs`
- Analysis focus:
  - which DSL rows say something that the repairs make untrue or leave unsaid: the folder that is compared, and the time that must have been measured
- Arrangement rationale: one interface, one wave.
- Delegation order:
  - 1. Hand off to `/axb-dsl-refine`

`/axb-api-plan` is skipped: there is no API surface. `/axb-data-plan` is skipped: nothing is kept differently.
