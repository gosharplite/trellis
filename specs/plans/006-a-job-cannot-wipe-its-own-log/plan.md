# System Analysis Plan

## Project Structure

### Document Structure (this feature)

```text
specs/plans/006-a-job-cannot-wipe-its-own-log/
├── spec.md
├── checklists/requirements.md
├── truth-delta.md
├── features/acceptance/*.feature
├── research.md
├── plan.md
└── tasks.md
```

There is no `ui/`: nothing is shown differently. `/axb-ui-plan` was not run.

**Truth this feature maintains**: `specs/truth/techstack.md`, two rows (`/axb-technical-research`); two features and seven DSL rows under `specs/truth/features/cli/` (`/axb-dsl-refine`). `specs/truth/data/` is not touched: the log is the same file in the same place.

### Source Structure (repository root)

```text
src/
├── process.rs         # `start_job`: a pipe for the job, the copying process, when the end of a job is told; `copy_output`
├── main.rs            # `trellis copy-output <log>`, the way trellis starts itself as that process
└── app.rs             # the log is made, and its path given on
tests/
├── bdd/harness.rs              # the helper can cut its standard output to nothing
├── bdd/steps_jobs.rs           # a job that writes by name, that cuts, that writes after a kill; the report and the file, exactly
├── bdd/steps_lifecycle.rs      # a job with last words
└── bdd/steps_shared.rs         # the output file of a job, exactly
```

**Structure Decision**: unchanged — one crate, one binary. The copying process is trellis itself with another first argument, so that the crate still builds one program and nothing else has to be on the machine.

## Analysis Process Planning

### System Interface Inventory

This requirement's inventory finds `2` system interfaces.

1. `Command line, turns and jobs`
   - Endpoint type: CLI
   - Main interfaces: what a job has as its standard output and standard error; what a report holds; what happens to a job and its output when trellis is killed or ends; `trellis copy-output`
   - Requirement basis: FR-001 to FR-006; EC-001 to EC-003
   - Delegation: Taken over by: `/axb-dsl-refine`
2. `Kept state`
   - Endpoint type: data (files in the StateFolder)
   - Main interfaces: the log of a job
   - Requirement basis: FR-001, FR-003, FR-005
   - Delegation: none needed — reviewed here: the file, its place and its rights are as before; only who writes it changes. `/axb-data-plan` is skipped.

The conversation screen is not part of this requirement.

### Analysis Process Arrangement

#### Wave 1

- Parallel analysis interfaces:
  - `Command line, turns and jobs`
- Analysis focus:
  - the acceptance journeys as atomic rules with one act each, in the modules `jobs` and `lifecycle`; `trellis copy-output` is how trellis starts itself and is not offered to a person, so it gets no feature of its own
- Arrangement rationale: one interface to analyse, one wave.
- Delegation order:
  - 1. Hand off to `/axb-dsl-refine`

`/axb-api-plan` is skipped: there is no API surface. `/axb-data-plan` is skipped: nothing is kept differently.
