# System Analysis Plan

## Project Structure

### Document Structure (this feature)

```text
specs/plans/001-conversation-screen-and-reporting-job/
├── spec.md
├── checklists/requirements.md
├── truth-delta.md
├── features/acceptance/*.feature
├── ui/ui-plan.md
├── ui/screens/*.txt
├── research.md
├── plan.md
└── tasks.md
```

**Truth this feature maintains**: `specs/truth/techstack.md` (`/axb-technical-research`); `specs/truth/data/data-model.dbml` (`/axb-data-plan`); `specs/truth/features/cli/dsl.md` and `specs/truth/features/cli/{conversation,jobs,queue,lifecycle}/` (`/axb-dsl-refine`). There is no `specs/truth/contracts/`.

### Source Structure (repository root)

```text
Cargo.toml, Cargo.lock, Makefile
src/
├── main.rs            # arguments, refusals, exit codes
├── app.rs             # the loop: events in, turns, jobs, state and screen out
├── queue.rs           # the order of prompts and reports
├── state.rs           # the StateFolder: state.json, lock, job logs
├── wake.rs            # the wake prompt
├── process.rs         # starting and ending turns and jobs
├── bg.rs              # `trellis bg` and the connection to the running trellis
├── input.rs           # the input line
├── screen.rs          # conversation, status line, input line
└── text.rs            # making foreign text safe to show
tests/
├── bdd.rs             # the runner
├── bdd/               # harness and steps, one file per module
└── support/tellme     # the stand-in
```

**Structure Decision**: one crate, one binary. The parts that hold rules (`queue`, `state`, `wake`, `input`, `text`) do no terminal or process work, so that they can be tested alone.

## Analysis Process Planning

### System Interface Inventory

This requirement's inventory finds `3` system interfaces.

1. `Conversation screen`
   - Endpoint type: CLI interactive TUI
   - Main interfaces: prompts, replies, progress, notices, status line, keys
   - Requirement basis: FR-001 to FR-007, FR-013, FR-019, FR-022, FR-024; EC-001 to EC-003, EC-008
   - Delegation: Taken over by: the PM's `ui/ui-plan.md` and `ui/screens/*.txt`, reviewed only
2. `Command line, turns and jobs`
   - Endpoint type: CLI
   - Main interfaces: `trellis`, `trellis bg`, exit codes, the runs of `tellme`, wake prompts
   - Requirement basis: FR-002, FR-007 to FR-018, FR-020, FR-025, FR-026
   - Delegation: Taken over by: `/axb-dsl-refine`
3. `Kept state`
   - Endpoint type: data (JSON file in the StateFolder)
   - Main interfaces: jobs, waiting prompts, the running prompt, their life cycles
   - Requirement basis: FR-009, FR-021 to FR-025; EC-007, EC-009; NFR-002
   - Delegation: `/axb-data-plan`

### Analysis Process Arrangement

#### Wave 1

- Parallel analysis interfaces:
  - `Kept state`
  - `Conversation screen`
- Analysis focus:
  - `Kept state`: what must survive the end of trellis, and what a start does with it
  - `Conversation screen`: can the frames be drawn with two redrawn lines under a scrolling conversation
- Arrangement rationale: neither needs the other's result; the features of Wave 2 name states of both.
- Delegation order:
  - 1. Launch `/axb-data-plan`
  - 2. Review the UI plan

#### Wave 2

- Parallel analysis interfaces:
  - `Command line, turns and jobs`
- Analysis focus:
  - the acceptance journeys as atomic rules with one act each, on the four modules `conversation`, `jobs`, `queue`, `lifecycle`
- Arrangement rationale: the steps assert on the kept state and on the screen fixed in Wave 1.
- Delegation order:
  - 1. Hand off to `/axb-dsl-refine`

### Review of the UI plan

Implementable as drawn. Two limits, accepted: when the terminal is made narrower while trellis runs, the terminal re-wraps what is already shown, and an old status line may stay in the conversation; an input longer than the line scrolls sideways instead of growing.

`/axb-api-plan` is skipped: there is no API surface.
