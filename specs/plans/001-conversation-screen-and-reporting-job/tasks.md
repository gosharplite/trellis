# Tasks: The conversation screen and one background job that reports

**Plan Package**: `specs/plans/001-conversation-screen-and-reporting-job`

**Core Inputs**: `spec.md`, `plan.md`, `research.md`, `truth-delta.md`, `specs/truth/techstack.md`, `specs/truth/data/data-model.dbml`, `specs/truth/features/cli/**`, `ui/**`

## Task Binding Contract

- Every development task corresponds to an `ADD` of `truth-delta.md`; the `NOOP` of `/axb-api-plan` contributes no task.
- Setup and Foundational tasks may come from a Decision of `research.md` alone.
- A task is checked off only after its own verification. Truth is referenced as `specs/truth/**`.

## Phase 1: Setup

**Goal**: An empty program and an empty test run, with every dependency of this round.

- [X] T001 Create the crate and its dependencies
  - Read: `specs/truth/techstack.md` -> `Terminal program (cli)`, `Data`; `research.md` -> Decisions 1, 4, 5
  - Packages: `crossterm`, `unicode-width`, `rustix`, `signal-hook`, `serde`, `serde_json`, `tempfile`; for tests `cucumber`, `tokio`, `portable-pty`, `vt100`
  - `Cargo.lock` is committed; `target/` stays ignored
- [X] T002 Create the `Makefile` with the gate `check`
  - Read: `specs/truth/techstack.md` -> `Testing & Verification`; `research.md` -> Decision 12
  - `make check` = format check, `clippy` with warnings as errors, `cargo test`
- [X] T003 Smoke test: `cargo build` and an empty `cucumber` run through `make check`
  - Read: `specs/truth/techstack.md` -> `Testing & Verification`; `research.md` -> Decision 2
  - No DSL semantics, no product behaviour

## Phase 2: Foundational

**Goal**: What every later step needs: the stand-in, the harness, and module shells.

- [X] T004 The stand-in `tellme`: `tests/support/tellme`
  - Read: `research.md` -> Decisions 3, 6; `specs/truth/features/cli/dsl.md` -> preamble
  - Only do: record prompt, start, end and environment of a run; print, hold, fail or run a command as the scenario says
  - Do not: decide anything about trellis's behaviour
- [X] T005 The harness: `tests/bdd/harness.rs`
  - Read: `research.md` -> Decision 3
  - Only do: workspace, pseudo-terminal, screen, typing, waiting, processes
  - Do not: steps of the DSL
- [X] T006 Module shells of the product as in `plan.md` -> `Source Structure`
  - Read: `research.md` -> Decision 5; `specs/truth/data/data-model.dbml`
  - Only do: argument parsing and the types for jobs and prompts
  - Do not: product behaviour of a feature

## Phase 3: Test Alignment & Implementation

**Goal**: Every sentence of this round has a step definition that runs. No product behaviour.

**DSL Reference**:

- Shared rows: `specs/truth/features/cli/dsl.md`. Module rows: `specs/truth/features/cli/{module}/dsl.md`.
- The column `cucumber Implementation Semantics` is the meaning of the step: `Invocation`, `Working state`, `Landing`, `Captured outputs`, `No-check` for Given and When; after `Must-check` the channels for Then.

**Markers**: `[BDD-RED]` — `ADD`; when done, the sentence runs and fails only by an assertion or missing product behaviour.

**Shared Must Read**: the DSL files above; `truth-delta.md` -> `/axb-dsl-refine`

**Boundary**:

- One sentence per task; only the test layer.
- The tasks of one module share one file (`tests/bdd/steps_<module>.rs`; the shared rows `steps_shared.rs`), so they run one after another. There is no Parallel Hint.

### `specs/truth/features/cli/dsl.md` → `tests/bdd/steps_shared.rs`

- [X] T007 [BDD-RED] `Given: a conversation is open on the workspace "{workspace}"`
- [X] T008 [BDD-RED] `Given: a turn is running for the prompt "{prompt}"`
- [X] T009 [BDD-RED] `Given: job {number} is running`
- [X] T010 [BDD-RED] `Given: a turn is running while job {number} is running`
- [X] T011 [BDD-RED] `When: the operator starts trellis`
- [X] T012 [BDD-RED] `When: the operator sends the prompt "{prompt}"`
- [X] T013 [BDD-RED] `When: the running turn ends`
- [X] T014 [BDD-RED] `When: job {number} ends with exit code {code}`
- [X] T015 [BDD-RED] `Then: the screen shows "{text}"`
- [X] T016 [BDD-RED] `Then: turns run for these prompts, in this order:`
- [X] T017 [BDD-RED] `Then: no further turn runs`
- [X] T018 [BDD-RED] `Then: the turn is still running`
- [X] T019 [BDD-RED] `Then: the reply to "{prompt}" appears after the prompt`
- [X] T020 [BDD-RED] `Then: the command is refused with a line that names "{text}"`
- [X] T021 [BDD-RED] `Then: the report gives the command of job {number}, the result "{result}" and the file with its output`

### `specs/truth/features/cli/conversation/dsl.md` → `tests/bdd/steps_conversation.rs`

- [X] T022 [BDD-RED] `Given: the operator has chosen the workspace "{workspace}"`
- [X] T023 [BDD-RED] `Given: no workspace is chosen`
- [X] T024 [BDD-RED] `Given: the chosen workspace is not a folder`
- [X] T025 [BDD-RED] `Given: the operator has typed "{text}" without sending it`
- [X] T026 [BDD-RED] `Given: a reply has appeared after the operator typed "{text}"`
- [X] T027 [BDD-RED] `Given: the turn for "{prompt}" will fail with exit code {code}, saying "{reason}"`
- [X] T028 [BDD-RED] `Given: a turn has failed in the open conversation`
- [X] T029 [BDD-RED] `Given: the reply to "{prompt}" will hold sequences that clear the screen and rename the window`
- [X] T030 [BDD-RED] `Given: the turn for "{prompt}" will leave a process behind that keeps its output open`
- [X] T031 [BDD-RED] `When: trellis is started without a terminal`
- [X] T032 [BDD-RED] `When: the operator sends an empty line`
- [X] T033 [BDD-RED] `When: the operator pastes these lines and sends them:`
- [X] T034 [BDD-RED] `When: the operator adds "{text}" and sends the line`
- [X] T035 [BDD-RED] `When: the agent reports the progress "{text}"`
- [X] T036 [BDD-RED] `Then: one turn runs with exactly these lines:`
- [X] T037 [BDD-RED] `Then: the input line still holds "{text}"`
- [X] T038 [BDD-RED] `Then: the control sequences have had no effect`
- [X] T039 [BDD-RED] `Then: the turn ends although the process is still there`

### `specs/truth/features/cli/jobs/dsl.md` → `tests/bdd/steps_jobs.rs`

- [X] T040 [BDD-RED] `Given: no trellis can be reached`
- [X] T041 [BDD-RED] `When: the agent puts a long command in the background`
- [X] T042 [BDD-RED] `When: the agent, in the folder "{folder}" with "{name}" set to "{value}", puts a command in the background that prints both`
- [X] T043 [BDD-RED] `When: the agent puts a program that does not exist in the background`
- [X] T044 [BDD-RED] `When: somebody puts a command in the background with trellis`
- [X] T045 [BDD-RED] `When: job {number} is ended by signal {signal}`
- [X] T046 [BDD-RED] `When: job {number} prints "{text}" and ends`
- [X] T047 [BDD-RED] `When: job {number} prints {count} lines and ends`
- [X] T048 [BDD-RED] `Then: the agent gets the number {number} within {seconds} second, while the job is still running`
- [X] T049 [BDD-RED] `Then: the output of job {number} names the folder "{folder}" and "{value}"`
- [X] T050 [BDD-RED] `Then: no job has been started`
- [X] T051 [BDD-RED] `Then: the command has not run`
- [X] T052 [BDD-RED] `Then: the first line of the report names job {number} and says that it is not user input`
- [X] T053 [BDD-RED] `Then: the report holds the output "{text}"`
- [X] T054 [BDD-RED] `Then: the report leaves the output out, and its file holds all {count} lines`

### `specs/truth/features/cli/queue/dsl.md` → `tests/bdd/steps_queue.rs`

- [X] T055 [BDD-RED] `Given: these are waiting, in the order they came:`
- [X] T056 [BDD-RED] `Given: a turn is running for the report of job {number}`

### `specs/truth/features/cli/lifecycle/dsl.md` → `tests/bdd/steps_lifecycle.rs`

- [X] T057 [BDD-RED] `Given: the operator has asked to leave once`
- [X] T058 [BDD-RED] `Given: the terminal closed while job {number} was running`
- [X] T059 [BDD-RED] `Given: trellis was killed while job {number} was running`
- [X] T060 [BDD-RED] `Given: trellis is open again after job {number} was cut off`
- [X] T061 [BDD-RED] `Given: trellis is open again after the terminal closed on the waiting report of job {number}`
- [X] T062 [BDD-RED] `Given: the terminal closed while the prompt "{prompt}" was waiting`
- [X] T063 [BDD-RED] `Given: the terminal closed while the prompt "{prompt}" was running`
- [X] T064 [BDD-RED] `Given: the kept state of the chosen workspace is damaged`
- [X] T065 [BDD-RED] `Given: a second trellis has been refused on the workspace of the open conversation`
- [X] T066 [BDD-RED] `When: the terminal closes`
- [X] T067 [BDD-RED] `When: the operator asks to leave`
- [X] T068 [BDD-RED] `When: the operator starts a second trellis on the same workspace`
- [X] T069 [BDD-RED] `Then: within {seconds} seconds nothing that trellis started is still running`
- [X] T070 [BDD-RED] `Then: the kept state lists job {number} as "{state}"`
- [X] T071 [BDD-RED] `Then: trellis has ended with exit code {code}`
- [X] T072 [BDD-RED] `Then: trellis is still open`
- [X] T073 [BDD-RED] `Then: job {number} has not been started again`
- [X] T074 [BDD-RED] `Then: the kept state is unchanged`

- [X] T075 subagent review (phase quality gate): no undefined or ambiguous step in any Test Scope; every step means what its row says

## Phase 4A: ADD Feature File - cli/conversation/opening-the-conversation.feature

**Goal**: `Feature: Opening the conversation` holds.

**Shared Must Read**:

- `specs/truth/features/cli/conversation/opening-the-conversation.feature` -> `Feature: Opening the conversation`
- `specs/truth/features/cli/conversation/dsl.md`, `specs/truth/features/cli/dsl.md` -> the rows the feature uses
- `truth-delta.md` -> the `ADD` of this feature; `research.md` -> Decisions 4, 6; `ui/ui-plan.md` -> `Screens & Flows`

**Boundary**:

- Touches `src/main.rs`, `src/app.rs`, `src/screen.rs`. No prompt is handled yet.

**Test Scope**:

- `specs/truth/features/cli/conversation/opening-the-conversation.feature`

- [X] T076 [BDD-GREEN] Make the Test Scope all green
- [X] T077 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4B: ADD Feature File - cli/conversation/sending-a-prompt.feature

**Goal**: `Feature: Sending a prompt` holds.

**Shared Must Read**:

- `specs/truth/features/cli/conversation/sending-a-prompt.feature` -> `Feature: Sending a prompt`
- `specs/truth/features/cli/conversation/dsl.md`, `specs/truth/features/cli/dsl.md` -> the rows the feature uses
- `truth-delta.md` -> the `ADD` of this feature; `research.md` -> Decisions 4, 6; `ui/ui-plan.md` -> `Screens & Flows`

**Boundary**:

- Touches `src/input.rs`, `src/process.rs`. One prompt at a time; what waits belongs to 4F.

**Test Scope**:

- `specs/truth/features/cli/conversation/sending-a-prompt.feature`

- [X] T078 [BDD-GREEN] Make the Test Scope all green
- [X] T079 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4C: ADD Feature File - cli/conversation/showing-a-turn.feature

**Goal**: `Feature: Showing a turn` holds.

**Shared Must Read**:

- `specs/truth/features/cli/conversation/showing-a-turn.feature` -> `Feature: Showing a turn`
- `specs/truth/features/cli/conversation/dsl.md`, `specs/truth/features/cli/dsl.md` -> the rows the feature uses
- `truth-delta.md` -> the `ADD` of this feature; `research.md` -> Decision 6; `ui/ui-plan.md` -> `Screens & Flows`

**Boundary**:

- Touches `src/text.rs`, `src/process.rs`. Nothing about jobs.

**Test Scope**:

- `specs/truth/features/cli/conversation/showing-a-turn.feature`

- [X] T080 [BDD-GREEN] Make the Test Scope all green
- [X] T081 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4D: ADD Feature File - cli/jobs/starting-a-job.feature

**Goal**: `Feature: Starting a job` holds.

**Shared Must Read**:

- `specs/truth/features/cli/jobs/starting-a-job.feature` -> `Feature: Starting a job`
- `specs/truth/features/cli/jobs/dsl.md`, `specs/truth/features/cli/dsl.md` -> the rows the feature uses
- `truth-delta.md` -> the `ADD` of this feature; `research.md` -> Decisions 7, 8; `ui/ui-plan.md` -> `Screens & Flows`

**Boundary**:

- Touches `src/bg.rs`, `src/process.rs`. The end of a job belongs to 4E.

**Test Scope**:

- `specs/truth/features/cli/jobs/starting-a-job.feature`

- [X] T082 [BDD-GREEN] Make the Test Scope all green
- [X] T083 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4E: ADD Feature File - cli/jobs/reporting-a-job.feature

**Goal**: `Feature: Reporting a job` holds.

**Shared Must Read**:

- `specs/truth/features/cli/jobs/reporting-a-job.feature` -> `Feature: Reporting a job`
- `specs/truth/features/cli/jobs/dsl.md`, `specs/truth/features/cli/dsl.md` -> the rows the feature uses
- `truth-delta.md` -> the `ADD` of this feature; `research.md` -> Decisions 8, 11; `ui/ui-plan.md` -> `Screens & Flows`

**Boundary**:

- Touches `src/wake.rs`, `src/app.rs`. The order among waiting prompts belongs to 4F.

**Test Scope**:

- `specs/truth/features/cli/jobs/reporting-a-job.feature`

- [X] T084 [BDD-GREEN] Make the Test Scope all green
- [X] T085 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4F: ADD Feature File - cli/queue/ordering-the-turns.feature

**Goal**: `Feature: Ordering the turns` holds.

**Shared Must Read**:

- `specs/truth/features/cli/queue/ordering-the-turns.feature` -> `Feature: Ordering the turns`
- `specs/truth/features/cli/queue/dsl.md`, `specs/truth/features/cli/dsl.md` -> the rows the feature uses
- `truth-delta.md` -> the `ADD` of this feature; `research.md` -> Decision 5; `ui/ui-plan.md` -> `Screens & Flows`

**Boundary**:

- Touches `src/queue.rs`, `src/screen.rs`. No state on disk.

**Test Scope**:

- `specs/truth/features/cli/queue/ordering-the-turns.feature`

- [X] T086 [BDD-GREEN] Make the Test Scope all green
- [X] T087 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4G: ADD Feature File - cli/lifecycle/ending-trellis.feature

**Goal**: `Feature: Ending trellis` holds.

**Shared Must Read**:

- `specs/truth/features/cli/lifecycle/ending-trellis.feature` -> `Feature: Ending trellis`
- `specs/truth/features/cli/lifecycle/dsl.md`, `specs/truth/features/cli/dsl.md` -> the rows the feature uses
- `truth-delta.md` -> the `ADD` of this feature; `research.md` -> Decisions 9, 10; `ui/ui-plan.md` -> `Screens & Flows`
- `specs/truth/data/data-model.dbml` -> `jobs`, `prompts`

**Boundary**:

- Touches `src/state.rs`, `src/process.rs`. What a new start does belongs to 4H.

**Test Scope**:

- `specs/truth/features/cli/lifecycle/ending-trellis.feature`

- [X] T088 [BDD-GREEN] Make the Test Scope all green
- [X] T089 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4H: ADD Feature File - cli/lifecycle/starting-again.feature

**Goal**: `Feature: Starting again` holds.

**Shared Must Read**:

- `specs/truth/features/cli/lifecycle/starting-again.feature` -> `Feature: Starting again`
- `specs/truth/features/cli/lifecycle/dsl.md`, `specs/truth/features/cli/dsl.md` -> the rows the feature uses
- `truth-delta.md` -> the `ADD` of this feature; `research.md` -> Decision 9; `ui/ui-plan.md` -> `Screens & Flows`
- `specs/truth/data/data-model.dbml` -> `jobs`, `prompts`

**Boundary**:

- Touches `src/state.rs`, `src/app.rs`. No job is ever started again.

**Test Scope**:

- `specs/truth/features/cli/lifecycle/starting-again.feature`

- [X] T090 [BDD-GREEN] Make the Test Scope all green
- [X] T091 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4W: Witness Pins - what cannot be seen from outside

**Goal**: Each claim below has a test that turns red when its mechanism is broken.

**Shared Must Read**: `specs/truth/techstack.md` -> `Testing & Verification`; `spec.md` -> EC-010, NFR-002; `specs/truth/data/data-model.dbml` -> `jobs.number`

**Boundary**: unit tests beside the code; no change of behaviour.

- [X] T092 [WITNESS] A line of a job's output cannot pose as a line of the wake prompt
  - Dependencies: T084
  - Read: `spec.md` -> EC-010; `research.md` -> Decision 11
  - Test Scope: unit tests of `src/wake.rs`
  - Falsifier: output lines are written without their `| ` prefix
  - Target: `src/wake.rs`
- [X] T093 [WITNESS] The StateFolder, its files and the socket's folder are closed to other users
  - Dependencies: T088
  - Read: `spec.md` -> NFR-002; `research.md` -> Decisions 7, 9
  - Test Scope: unit tests of `src/state.rs` and `src/bg.rs`
  - Falsifier: the folder is created, or a file is opened, with the default mode
  - Target: `src/state.rs`, `src/bg.rs`
- [X] T094 [WITNESS] A job's number is never used twice in a workspace
  - Dependencies: T090
  - Read: `specs/truth/data/data-model.dbml` -> `jobs.number`
  - Test Scope: unit tests of `src/state.rs`
  - Falsifier: numbering starts at 1 at every start
  - Target: `src/state.rs`

## Phase 4R: What the review of the code found

**Goal**: Ten defects that the tests of 4A to 4W did not see are gone.

- [X] T098 [BDD-RED] The new sentences `job {number} has ended and left a process behind`, `a turn is running that prints without end` and `the agent puts a program that does not exist in the background, without arguments`
- [X] T099 [BDD-GREEN] `ending-trellis.feature` and `starting-a-job.feature` green with their new examples (FR-020, SC-004, EC-005)
- [X] T100 Unit tests: groups made by children, what ended children left, what does not listen (`src/process.rs`); reports put back (`src/queue.rs`); long commands (`src/wake.rs`); long lines (`src/text.rs`)
- [X] T101 Without a test of their own, tried by hand once, and no claim of `spec.md`: a start with `SIGCHLD` ignored; a window made narrower in four steps

## Phase 4S: What the review of the pull request found

**Goal**: The review's items 1, 2 and 7, and the wording of item 5, are settled; the rest is left to a later round.

- [X] T102 [BDD-RED] The new sentences in `jobs/dsl.md` and `lifecycle/dsl.md`, with new examples in `reporting-a-job.feature`, `ending-trellis.feature` and `starting-again.feature`
- [X] T103 [BDD-GREEN] Turns and jobs in a session of their own; what they leave behind is found by it (EC-012, FR-020; `src/process.rs`)
- [X] T104 [BDD-GREEN] A report whose turn failed is held (EC-011; `src/app.rs`)
- [X] T105 [BDD-GREEN] After a kill the screen and the report say that something may still be running (EC-007; `src/app.rs`, `src/state.rs`)
- [X] T106 The state kept before a turn and before a job starts has examples of its own: trellis is killed by the first act of each (FR-022, FR-024)
- [X] T107 [WITNESS] A stranger with the number of an ended child is left alone (`src/process.rs`)
- [X] T108 The end of a turn and of a job is kept before it is shown (`src/app.rs`): a kill between the two made an answered prompt look cut off, and `starting-again.feature` fail now and then

## Phase 4T: What the second review of the pull request found

**Goal**: The gate is green every time, and the small points that need no decision are settled; the rest is T3 in `STATUS.md`.

- [X] T109 The unit tests run one at a time (`.cargo/config.toml`): starting a process holds a copy of every open file for a moment, also of another test's lock or script
- [X] T110 [BDD-GREEN] Leaving is asked for again after a turn or a job has started since the question; this has examples now (EC-008)
- [X] T111 [BDD-GREEN] A report whose turn was cut off by the closing of the terminal has an example (FR-024)
- [X] T112 [BDD-GREEN] "May still be running" is shown for as long as the job is shown (EC-007)
- [X] T113 [WITNESS] A listing of processes that failed makes nothing forgotten (`src/process.rs`)

## Phase 4U: What the third review of the pull request found

**Goal**: A cut-off report cannot disappear from the screen unnoticed.

- [X] T114 [BDD-GREEN] The two examples of a report whose turn was cut off look at the screen too: the report is shown, and after a kill also that its turn may still be running (FR-024, EC-007)

## Phase 5: Delivery

- [X] T095 Check with the real `tellme` and a real model: a prompt, a job started by the agent, its report taken as an event, `tellme -l` afterwards
  - Read: `research.md` -> Decisions 6, 11; `spec.md` -> FR-010, FR-011, FR-026
  - Written down in `research.md` with command, result and commit
- [X] T096 Describe installing and using trellis in `README.md`; bring the domain model level with truth
  - Read: `README.md` -> *The domain model's authority*
- [X] T097 `make check` is green on the whole; the round's pull request is open

## Pre-Delivery Inventory & Coverage Cross-Reference

### 1. Pre-Delivery Orphan Coverage Sweep

- `truth-delta.md`: 4 rows of the tech stack → T001 to T005; 3 rows of the data model → T006, T088, T090; 8 features → T076 to T091; 5 DSL files → T007 to T074; 1 `NOOP` → none.
- `research.md`: Decisions 1, 4, 5 → T001; 2 → T003; 3 → T004, T005; 6 → T004 and 4A to 4C; 7, 8 → 4D, 4E; 9, 10 → 4G, 4H; 11 → 4E, T092; 12 → T002.
- Orphaned artifacts: 0.

### 2. Claim→Witness Ledger

| Claim ID | Source Spec / Truth Anchor | Claimed Effect (Atomic Effect Claim) | Witness Type | Bound Task / Decision Record | Discriminating Falsifier | Status |
|---|---|---|---|---|---|---|
| CLM-001 | FR-001 | opens on the workspace, runs nothing | `[BDD-GREEN]` | T076 | start a turn at the opening | proven |
| CLM-002 | FR-002, SC-001 | one turn per prompt, exact text | `[BDD-GREEN]`; blanks at the ends: unit test of `src/input.rs` | T078 | trim or split the text | proven |
| CLM-003 | FR-003 | reply below its prompt | `[BDD-GREEN]` | T078 | drop the reply | proven |
| CLM-004 | FR-004 | progress before the end | `[BDD-GREEN]` | T080 | show output only at the end | proven |
| CLM-005 | FR-005 | failure, reason, go on | `[BDD-GREEN]` | T080 | ignore the exit code | proven |
| CLM-006 | FR-006 | typed text survives arrivals | `[BDD-GREEN]` | T078 | clear the line at a reply | proven |
| CLM-007 | FR-007 | three refusals | `[BDD-GREEN]` | T076 | open anyway | proven |
| CLM-008 | FR-008, NFR-001 | number at once | `[BDD-GREEN]` | T082 | answer when the job ends | proven |
| CLM-009 | FR-009 | folder, environment, whole output | `[BDD-GREEN]` | T082 | run in trellis's folder | proven |
| CLM-010 | FR-010, SC-002 | report starts a turn, reply shown | `[BDD-GREEN]` | T084 | wait for a key | proven |
| CLM-011 | FR-011 | first line | `[BDD-GREEN]` | T084 | move the line down | proven |
| CLM-012 | FR-012 | content of the report | `[BDD-GREEN]` | T084 | leave the exit code out | proven |
| CLM-013 | FR-013 | notices of start and end | `[BDD-GREEN]` | T082 | no notice | proven |
| CLM-014 | FR-014 | refused without a trellis | `[BDD-GREEN]` | T082 | run the command alone | proven |
| CLM-015 | FR-015, SC-003 | no overlap | `[BDD-GREEN]` | T086 | start at once | proven |
| CLM-016 | FR-016 | prompts first | `[BDD-GREEN]` | T086 | plain order of arrival | proven |
| CLM-017 | FR-017 | one turn per report | `[BDD-GREEN]` | T086 | merge reports | proven |
| CLM-018 | FR-018 | no interruption | `[BDD-GREEN]` | T086 | end the turn at a prompt | proven |
| CLM-019 | FR-019 | what is waiting | `[BDD-GREEN]` | T086 | no counts | proven |
| CLM-020 | FR-020, SC-004 | everything ends | `[BDD-GREEN]` | T088, T099, T103 | leave the job; forget what an ended job left; look only in its process group; no limit for waiting lines | proven |
| CLM-021 | FR-021 | kept as cut off | `[BDD-GREEN]` | T088, T105 | do not write at the end; keep the turn as running | proven |
| CLM-022 | FR-022 | shown, not run again | `[BDD-GREEN]` | T090, T106 | start the job again; keep the job only after its start | proven |
| CLM-023 | FR-023 | report after the first prompt | `[BDD-GREEN]` | T090 | deliver at the start | proven |
| CLM-024 | FR-024 | shown, not run | `[BDD-GREEN]` | T090, T106, T111, T114 | put the prompt back; send a cut-off report again; do not show it; keep the turn only after its start | proven |
| CLM-025 | FR-025 | one live trellis | `[BDD-GREEN]` | T090 | no lock | proven |
| CLM-026 | FR-026 | `tellme` by its command line | `[BDD-GREEN]` | T078 | any other call fails in the stand-in | proven |
| CLM-027 | EC-001, EC-002 | empty line; paste | `[BDD-GREEN]` | T078 | send at the first line break | proven |
| CLM-028 | EC-003, EC-004 | sequences; process left behind | `[BDD-GREEN]` | T080 | print raw; wait for the end of the output | proven |
| CLM-029 | EC-005 | cannot be started | `[BDD-GREEN]` | T082, T099 | make a job anyway; give a single word to the shell | proven |
| CLM-030 | EC-006 | ended by a signal | `[BDD-GREEN]` | T084 | report exit code 0 | proven |
| CLM-031 | EC-007, EC-009 | killed: cut off, perhaps still running; damaged state | `[BDD-GREEN]` | T090, T105, T112, T114 | believe the state; the wording of an ordinary end; no word about a report's turn; start empty | proven |
| CLM-032 | EC-008 | asked twice, and again after a new start | `[BDD-GREEN]` | T088, T110 | leave at once; keep the first question | proven |
| CLM-033 | NFR-003 | stand-in only | `[BDD-GREEN]` | T078 | `tellme` of the machine on `PATH` first | proven |
| CLM-034 | EC-010 | output cannot pose as the report | `[WITNESS]` | T092 | no prefix | proven |
| CLM-035 | NFR-002 | closed to other users | `[WITNESS]` | T093 | default modes | proven |
| CLM-036 | `jobs.number` | never used twice | `[WITNESS]` | T094 | count from 1 at every start | proven |
| CLM-037 | EC-011 | report comes again after a failed turn | `[BDD-GREEN]` | T104 | drop the report | proven |
| CLM-038 | EC-012 | no terminal for turns and jobs | `[BDD-GREEN]` | T103 | only a process group of its own | proven |
| CLM-039 | `research.md`, Decision 10 | a stranger is left alone; a failed listing forgets nothing | `[WITNESS]` | T107, T113 | end every session with a remembered number; take no listing for nobody left | proven |

Unwitnessed and unapproved claims: 0.
