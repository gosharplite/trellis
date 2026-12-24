# Tasks: A job cannot wipe its own log

**Plan Package**: `specs/plans/006-a-job-cannot-wipe-its-own-log`

**Core Inputs**: `spec.md`, `plan.md`, `research.md`, `truth-delta.md`, `specs/truth/techstack.md`, `specs/truth/features/cli/**`

## Task Binding Contract

- Every development task corresponds to an `ADD` or a `MODIFY` of `truth-delta.md`, or to a Decision of `research.md`; the `NOOP` rows contribute no task.
- A task is checked off only after its own verification. Truth is referenced as `specs/truth/**`.

There is no Phase 1 (Setup): the round adds no technology and no package.

## Phase 2: Foundational

**Goal**: What the steps need: a job that can cut its own output, the same on both systems.

- [X] T001 The helper of the stand-ins can cut its standard output to nothing
  - Read: `specs/truth/techstack.md` -> `Testing & Verification`, the row *Helper of the stand-ins*; `research.md` -> Decision 6
  - Only do: `tests/bdd/harness.rs` — `standin empty-output`
  - Do not: write a step

## Phase 3: Test Alignment & Implementation

**Goal**: Every sentence of this round has a step definition that runs. No product behaviour.

**DSL Reference**:

- Shared rows: `specs/truth/features/cli/dsl.md`. Module rows: `specs/truth/features/cli/{jobs,lifecycle}/dsl.md`.
- The column `cucumber Implementation Semantics` is the meaning of the step: `Invocation`, `Working state`, `Landing`, `Captured outputs`, `No-check` for Given and When; after `Must-check` the channels for Then.

**Markers**: `[BDD-RED]` — `ADD`; when done, the sentence runs and fails only by an assertion or missing product behaviour.

**Shared Must Read**: the DSL files above; `truth-delta.md` -> `/axb-dsl-refine`

**Boundary**:

- One sentence per task; only the test layer.
- The tasks of one file run one after another. There is no Parallel Hint.

### `specs/truth/features/cli/dsl.md` → `tests/bdd/steps_shared.rs`

- [X] T002 [BDD-RED] `Then: the output file of job {number} holds exactly these lines:`

### `specs/truth/features/cli/jobs/dsl.md` → `tests/bdd/steps_jobs.rs`

- [X] T003 [BDD-RED] `When: job {number} prints two lines, writes "{text}" with "{how}", prints a last line and ends`
- [X] T004 [BDD-RED] `When: job {number} prints two lines, cuts its standard output to nothing, prints a last line and ends`
- [X] T005 [BDD-RED] `When: trellis is killed, and after that job {number} prints "{first}", waits a second, prints "{second}" and ends`
- [X] T006 [BDD-RED] `Then: the report holds exactly these lines of output, and so does its file:`
- [X] T007 [BDD-RED] `Then: nothing is left that copies the output of job {number}`

### `specs/truth/features/cli/lifecycle/dsl.md` → `tests/bdd/steps_lifecycle.rs`

- [X] T008 [BDD-RED] `Given: job {number} is running and will print "{words}" when it is asked to end`

## Phase 4A: MODIFY Feature File - cli/jobs/reporting-a-job.feature

**Goal**: `Feature: Reporting a job` holds, with its two new rules.

**Shared Must Read**:

- `specs/truth/features/cli/jobs/reporting-a-job.feature` -> `Rule: a job cannot wipe its own output`; `Rule: the output of a job reaches its file also after trellis was killed`
- `specs/truth/features/cli/jobs/dsl.md`, `specs/truth/features/cli/dsl.md` -> the rows the rules use
- `truth-delta.md` -> the `MODIFY` of this feature; `research.md` -> Decisions 1 to 4

**Boundary**:

- Touches `src/process.rs` (`start_job`, the copying process, `copy_output`), `src/main.rs` (`copy-output`), `src/app.rs` (the log's path).

**Test Scope**:

- `specs/truth/features/cli/jobs/reporting-a-job.feature`

- [X] T009 [BDD-GREEN] Make the Test Scope all green
- [X] T010 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4B: MODIFY Feature File - cli/lifecycle/ending-trellis.feature

**Goal**: `Feature: Ending trellis` holds, with its new rule.

**Shared Must Read**:

- `specs/truth/features/cli/lifecycle/ending-trellis.feature` -> `Rule: what a job writes while it is being ended is in its file`
- `specs/truth/features/cli/lifecycle/dsl.md`, `specs/truth/features/cli/dsl.md` -> the rows the rule uses
- `truth-delta.md` -> the `MODIFY` of this feature

**Boundary**:

- Nothing beyond 4A.

**Test Scope**:

- `specs/truth/features/cli/lifecycle/ending-trellis.feature`

- [X] T011 [BDD-GREEN] Make the Test Scope all green
- [X] T012 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4C: Every other feature

**Goal**: A job that leaves its output alone is reported as before (EC-001 to EC-003, FR-006).

**Test Scope**:

- `specs/truth/features/cli/` — all 8 features

- [X] T013 [REGRESSION] The whole Test Scope is green

## Phase 4W: Witness Pins

**Goal**: Each repair is seen to be the reason its check passes, where a check can show it.

**Shared Must Read**: `research.md` -> Decision 5; `spec.md` -> SC-003

**Boundary**: runs only; every change made for a run is taken back.

- [X] T014 [WITNESS] With one repair taken away, a scenario of this round fails
  - Dependencies: T009, T011
  - Test Scope: the scenarios *a job that cuts its standard output to nothing*, *a job that goes on writing*, *a job with last words*
  - Falsifier: the job gets the file itself; the copying process ends with its parent; the copying process copies nothing
- [X] T015 Two parts of the repair are tried and found not pinned by any check of the gate, and are written down as that
  - Read: `research.md` -> Decisions 4, 5
  - The end of a job told at once: the 16 scenarios of the reports passed 5 times of 5. The review then pinned it by hand on Linux (T023)
  - The copying process in the session of trellis: *a job with last words* passed 3 times of 3 without it. It stays as a precaution, and is no claim of `spec.md`

## Phase 4R: What the review of the pull request found

**Goal**: The findings of the review of pull request #12, run on Linux, are answered on this branch.

**Shared Must Read**: the review in the comments of pull request #12; `spec.md` -> FR-007, FR-008; `research.md` -> Decisions 4, 7, 8

**Boundary**: `src/process.rs`, `src/wake.rs`, `src/state.rs` and their unit tests; one scenario and its step.

- [X] T020 [BDD-RED] `Given: the file of the program was replaced by a new one while the conversation is open`, and a rule in `starting-a-job.feature`
  - Found by the review: after a new trellis was installed over the old file, a running trellis could start no job any more
  - The harness can start trellis from a copy of the built program. **Not red on the Mac**: there the old name leads to the new file, and the scenario passes without the repair. It can fail on Linux only
- [X] T021 [BDD-GREEN] trellis starts the program that is running, not the file it was started from
  - Read: `research.md` -> Decision 7; `spec.md` -> FR-008
  - Test Scope: `specs/truth/features/cli/jobs/starting-a-job.feature`
- [X] T022 [WITNESS] A log that could not be written is marked, the reading goes on, and the report says so
  - Found by the review: a job got no error any more when its log could not grow, and the report showed a cut log as whole
  - Read: `research.md` -> Decision 8; `spec.md` -> FR-007
  - Test Scope: unit tests of `src/process.rs` (`copy_into`) and of `src/wake.rs`
  - Falsifier: the reading stops at the first error; the report does not look for the mark
- [X] T023 The reviewer's way to pin Decision 4 was tried and cannot be a check of the gate
  - Read: `research.md` -> Decision 4
  - With the copying process stopped by a signal, the report comes early on macOS too with the repair in place: the stopped process has already taken the bytes out of the pipe. Measured: 0 bytes in the pipe, 0 in the log. The scenario was written, seen red for that reason, and taken out again. On Linux the reviewer's experiment stands as the pin, by hand

## Phase 5: Delivery

- [X] T016 The README says what holds for a job's output
  - Read: `README.md` -> *What stays*, *Limits*
- [X] T017 `make check` is green on the Mac, 5 times one after another
  - Read: `spec.md` -> NFR-001
  - 5 of 5 green, 2026-12-24: 34 unit tests, 87 scenarios, 295 steps each time. A few seconds after the last run no copying process was left.
  - Again after Phase 4R, at the last commit of the program: 5 of 5 green — 37 unit tests, 88 scenarios, 298 steps each time.
  - Before the program was changed, with the new steps: 1 of 87 scenarios red on the Mac — *a job that cuts its standard output to nothing*. The three examples of *a job that writes …* can be red on Linux only (`research.md`, Decision 1).
- [X] T018 `make check` is green on Linux on the same commit
  - Read: `spec.md` -> NFR-001; `STATUS.md` -> T8
  - Not done by the session that did the round: it was done on the Mac. Done by the reviewing session on the Linux workstation, at `7302f2b`, and written down in its review of pull request #12: `make check` green — 34 unit tests, 87 scenarios, 295 steps — and all tests 3 more times, with no copying process left; the scan for private names over the 839 added lines, 0 matches over 13 patterns.
  - **Red first, on Linux**: with the program of `main`, exactly 4 of 87 scenarios failed — the three examples of *a job that writes …* (`["oops", "last line"]` instead of four lines) and the job that cuts its output. That is the failure of the item, seen where it happens.
  - Phase 4R came after that run and changes the program again. The gate has to be run again on Linux at the last commit before the merge; that is not done yet.
- [X] T019 The round's pull request is open — pull request #12

## Pre-Delivery Inventory & Coverage Cross-Reference

### 1. Pre-Delivery Orphan Coverage Sweep

- `truth-delta.md`: 2 `MODIFY` rows of the tech stack → T001, T009, T021, T022; 3 `MODIFY` rows of features → T009 to T012, T020, T021; 8 `ADD` DSL rows → T002 to T008, T020; 3 `NOOP` rows → none.
- `research.md`: Decision 1 → T009, T014; 2 → T009; 3 → T005, T009, T014; 4 → T009, T015; 5 → T014, T015; 6 → T001, T004.
- Orphaned artifacts: 0.

### 2. Claim→Witness Ledger

| Claim ID | Source Spec / Truth Anchor | Claimed Effect (Atomic Effect Claim) | Witness Type | Bound Task / Decision Record | Discriminating Falsifier | Status |
|---|---|---|---|---|---|---|
| CLM-001 | FR-001, SC-001; techstack *Output of a job* | a job that cuts its standard output loses nothing | `[BDD-GREEN]`: *a job that cuts its standard output to nothing* | T009, T014 | the job gets the file itself | proven |
| CLM-002 | FR-001, SC-001 | a job that writes to its standard error or output by name, itself or by another program, loses nothing | `[BDD-GREEN]`: the three examples of *a job that writes …* | T009 | the job gets the file itself — on Linux only | proven — on Linux the three examples were red with the program of `main` and green on this branch, by the reviewing session |
| CLM-003 | FR-002 | the report holds exactly the lines of the log | `[BDD-GREEN]`: the four scenarios above | T009, T014 | the copying process copies nothing | proven |
| CLM-004 | FR-003, SC-002; techstack *Output of a job* | after trellis is killed a job goes on, and what it writes reaches its log | `[BDD-GREEN]`: *a job that goes on writing* | T009, T014 | the copying process ends with its parent | proven |
| CLM-005 | FR-004 | nothing is left of what copied a job's output | `[BDD-GREEN]`: *a job that goes on writing* | T009 | a copying process that waits for more | proven |
| CLM-006 | FR-005 | what a job writes while it is being ended is in its log | `[BDD-GREEN]`: *a job with last words* | T011, T014 | the copying process copies nothing | proven |
| CLM-007 | EC-001 to EC-003, FR-006 | a job that leaves its output alone is started, reported and refused as before | `[REGRESSION]`: all 8 features | T013 | a report with lines missing; a job started although its command cannot be | proven |
| CLM-008 | SC-003 | each repair matters, where a check can show it | `[WITNESS]`: three runs | T014, T015 | a scenario that passes without its repair | proven for three repairs; two precautions are not pinned (T015) |
| CLM-010 | FR-007; techstack *Output of a job* | a log that could not be written does not hold up or end the job, and the report says that the output is incomplete | `[WITNESS]`: unit tests of `src/process.rs` and `src/wake.rs` | T022 | the reading stops at the first error; the report does not look for the mark | proven |
| CLM-011 | FR-008 | a job can be started after the program's file was replaced | `[BDD-GREEN]`: *a new version is installed while the conversation is open* | T020, T021 | the program is started by the name it was started from — on Linux only | proven on macOS only as far as it can be: the scenario passes with and without the repair there; the repair was tried on Linux by the reviewing session, the scenario is to be seen red and green there (T018) |
| CLM-009 | NFR-001 | the gate passes on macOS and on Linux | the gate on both | T017, T018 | a red run | proven on macOS; on Linux proven at `7302f2b` by the reviewing session, to be run again at the last commit (T018) |
