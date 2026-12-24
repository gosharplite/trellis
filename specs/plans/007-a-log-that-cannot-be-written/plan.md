# System Analysis Plan

## Project Structure

### Document Structure (this feature)

```text
specs/plans/007-a-log-that-cannot-be-written/
├── spec.md
├── checklists/requirements.md
├── truth-delta.md
├── features/acceptance/*.feature
├── research.md
├── plan.md
└── tasks.md
```

There is no `ui/`: nothing is shown differently. `/axb-ui-plan` was not run.

**Truth this feature maintains**: `specs/truth/techstack.md`, two rows (`/axb-technical-research`); `specs/truth/data/data-model.dbml`, one field and one note (`/axb-data-plan`); `specs/truth/features/cli/jobs/reporting-a-job.feature` and `specs/truth/features/cli/jobs/dsl.md` (`/axb-dsl-refine`).

### Source Structure (repository root)

```text
src/
├── process.rs         # the copying process says what is lost, and trellis listens; when the end of a job is told
├── state.rs           # a new log starts without a mark; why output is missing is kept with the job
├── wake.rs            # what the report says, and from where it knows it
├── app.rs             # keeps the reason as soon as it is told, and listens for it when trellis ends
└── main.rs            # the last words of the copying process, also when nobody listens
tests/
├── bdd/harness.rs     # trellis under a limit on the size of files; a job's folder closed to new files
└── bdd/steps_jobs.rs  # the steps of this round
```

**Structure Decision**: unchanged — one crate, one binary.

## Analysis Process Planning

### System Interface Inventory

This requirement's inventory finds `2` system interfaces.

1. `Kept state`
   - Endpoint type: data (files in the StateFolder)
   - Main interfaces: what is kept of a job; the mark beside its log
   - Requirement basis: FR-001, FR-002, FR-004, FR-006
   - Delegation: `/axb-data-plan`
2. `Command line, turns and jobs`
   - Endpoint type: CLI
   - Main interfaces: what a report says about missing output, and when it comes; what a job meets when nobody copies its output
   - Requirement basis: FR-001, FR-003 to FR-005, FR-007 to FR-009; EC-001 to EC-003
   - Delegation: Taken over by: `/axb-dsl-refine`

The conversation screen is not part of this requirement.

### Analysis Process Arrangement

#### Wave 1

- Parallel analysis interfaces:
  - `Kept state`
- Analysis focus:
  - what has to be known at the next start, and by which of the two ways: the job's own row, or the file beside its log
- Arrangement rationale: the words of the features about marks rest on what the mark is.
- Delegation order:
  - 1. Launch `/axb-data-plan`

#### Wave 2

- Parallel analysis interfaces:
  - `Command line, turns and jobs`
- Analysis focus:
  - the acceptance journeys as atomic rules with one act each, in the module `jobs`; `trellis copy-output` is how trellis starts itself and is not offered to a person, so it gets no feature of its own
- Arrangement rationale: one interface, after the data it speaks of.
- Delegation order:
  - 1. Hand off to `/axb-dsl-refine`

`/axb-api-plan` is skipped: there is no API surface.
