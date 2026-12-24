# Tasks: A job's log that cannot be written

**Plan Package**: `specs/plans/007-a-log-that-cannot-be-written`

**Core Inputs**: `spec.md`, `plan.md`, `research.md`, `truth-delta.md`, `specs/truth/techstack.md`, `specs/truth/data/data-model.dbml`, `specs/truth/features/cli/**`

## Task Binding Contract

- Every development task corresponds to an `ADD` or a `MODIFY` of `truth-delta.md`, or to a Decision of `research.md`; the `NOOP` rows contribute no task.
- A task is checked off only after its own verification. Truth is referenced as `specs/truth/**`.

There is no Phase 1 (Setup): the round adds no technology and no package.

## Phase 2: Foundational

**Goal**: What the steps need: a trellis that meets a full log, and a hand on the copying process.

- [X] T001 The helper of the stand-ins starts a program under a limit on the size of files, and the bench can start trellis through it
  - Read: `specs/truth/techstack.md` -> `Testing & Verification`, the row *Helper of the stand-ins*; `research.md` -> Decision 8
  - Only do: `tests/bdd/harness.rs` — `standin limit-files <bytes> <program> [<argument>…]`, and a limit in the bench that `start_trellis` heeds
  - Do not: write a step
- [X] T002 The bench knows the copying process of a job, and gives the folder of the output files its rights back at the end
  - Read: `research.md` -> Decision 8
  - Only do: `tests/bdd/harness.rs`
  - Do not: write a step

## Phase 3: Test Alignment & Implementation

**Goal**: Every sentence of this round has a step definition that runs. No product behaviour.

**DSL Reference**:

- Module rows: `specs/truth/features/cli/jobs/dsl.md`. Shared rows used, all unchanged: `job {number} is running`, `the screen shows "{text}"` in `specs/truth/features/cli/dsl.md`.
- The column `cucumber Implementation Semantics` is the meaning of the step: `Invocation`, `Working state`, `Landing`, `Captured outputs`, `No-check` for Given and When; after `Must-check` the channels for Then.

**Markers**: `[BDD-RED]` — `ADD`; when done, the sentence runs and fails only by an assertion or missing product behaviour.

**Shared Must Read**: the DSL file above; `truth-delta.md` -> `/axb-dsl-refine`

**Boundary**:

- One sentence per task; only the test layer.
- All sentences are in one file, `tests/bdd/steps_jobs.rs`, so the tasks run one after another. There is no Parallel Hint.

### `specs/truth/features/cli/jobs/dsl.md` → `tests/bdd/steps_jobs.rs`

- [X] T003 [BDD-RED] `Given: a failed start has left the mark that output of job {number} is missing`
- [X] T004 [BDD-RED] `Given: job {number} is running where no file can grow beyond {bytes} bytes`
- [X] T005 [BDD-RED] `Given: no new file can be made beside the output file of job {number}`
- [X] T028 [BDD-RED] `Given: job {number} has printed {count} lines, and trellis was killed and is open again`
- [X] T006 [BDD-RED] `When: job {number} prints {count} lines, leaves a process behind and ends, while the copying of its output stands still`
- [X] T007 [BDD-RED] `When: the copying of job {number}'s output is killed, and after that the job prints {count} lines and ends`
- [X] T008 [BDD-RED] `Then: the report says that output is missing, because "{reason}"`
- [X] T009 [BDD-RED] `Then: the report does not say that output is missing`
- [X] T010 [BDD-RED] `Then: the report of job {number} comes within {seconds} seconds, while the process it left behind is still running`
- [X] T011 The new scenarios run against the program as it is: no undefined step, and every failure is an assertion about the report or the job
  - 7 of the 8 fail, each in its last step, on Linux and on the Mac the same ones (the one of T028 was seen on Linux only). *The output file cannot grow any more* passes: round 006 repaired that and held it by unit tests only

## Phase 4A: MODIFY Feature File - cli/jobs/reporting-a-job.feature

**Goal**: `Feature: Reporting a job` holds, with its six new rules.

**Shared Must Read**:

- `specs/truth/features/cli/jobs/reporting-a-job.feature` -> `Rule: a report says that output is missing, and why, when not all of it could be written`; `Rule: a report does not say that output is missing when none is`; `Rule: the end of a job is told soon, also when its last output cannot be written and a process holds it open`; `Rule: a job is not held up when nobody copies its output any more`
- `specs/truth/features/cli/jobs/dsl.md` -> the rows the rules use
- `specs/truth/data/data-model.dbml` -> `Table jobs`, `incomplete`; the note on the StateFolder
- `truth-delta.md` -> the `MODIFY` of this feature, the two of `/axb-data-plan` and the first of `/axb-technical-research`; `research.md` -> Decisions 1 to 7

**Boundary**:

- Touches `src/process.rs` (the copying process, who listens to it, when the end of a job is told), `src/state.rs` (`create_log`, the field `incomplete`), `src/wake.rs`, `src/app.rs` (`JobOutput`, and the end of trellis), `src/main.rs` (the last words of a process nobody listens to).
- `trellis copy-output <log>` keeps its meaning (`research.md`, Decision 7).

**Test Scope**:

- `specs/truth/features/cli/jobs/reporting-a-job.feature`

- [X] T012 [BDD-GREEN] Make the Test Scope all green
  - A first form was green with the seven scenarios there were then. Reading it again showed two faults that no check had: a reason that was told while the job ran was handed over only at the job's end, so a job that was cut off lost it; and the words about a panic begin with an empty line, which counted as no words. The first got a scenario (T028), the second a case in the unit test of T017
- [X] T013 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4B: Every other feature

**Goal**: A job whose output can all be written is started, refused and reported as before (FR-009, EC-002, EC-003).

**Test Scope**:

- `specs/truth/features/cli/` — all 8 features

- [X] T014 [REGRESSION] The whole Test Scope is green
  - 99 scenarios, 337 steps, with Phase 4R

## Phase 4W: Witness Pins

**Goal**: What cannot be seen from outside is held by a unit test, and each repair is seen to be the reason its check passes.

**Shared Must Read**: `spec.md` -> FR-002, FR-004 to FR-006, FR-008, EC-001 to EC-003, SC-001, SC-004; `research.md` -> Decisions 2 to 7

**Boundary**: unit tests of `src/process.rs`, `src/state.rs`, `src/wake.rs`; every change made for a run is taken back.

- [X] T015 [WITNESS] Copying that finds its log gone tells it and leaves no mark
  - Dependencies: T012
  - Test Scope: unit test of `src/process.rs` (`copy_into`)
  - Falsifier: a mark is left whatever the reason
- [X] T016 [WITNESS] The end of a job is told when nothing answers, and lost output ends the waiting at once
  - Dependencies: T012
  - Test Scope: unit tests of `src/process.rs` (`await_output`)
  - Falsifier: no limit; a sign that output is lost is not heeded before the log has its size
- [X] T017 [WITNESS] A copying process that is killed, or fails without a word, is noticed; its words come while it runs
  - Dependencies: T012
  - Test Scope: unit tests of `src/process.rs` (`listen`)
  - Falsifier: how the process ended is not looked at; its words are passed on only at its end
- [X] T018 [WITNESS] A reason that is not known leaves no empty brackets
  - Dependencies: T012
  - Test Scope: unit test of `src/wake.rs`
  - Falsifier: the brackets are always written
- [X] T019 [WITNESS] That output is missing is kept under its name in the data model, and the report is made from it without a mark
  - Dependencies: T012
  - Test Scope: unit tests of `src/state.rs` and `src/wake.rs`
  - Falsifier: the field is not kept; the report looks only for the mark
- [X] T020 [WITNESS] With one repair taken away, a check of this round fails
  - Dependencies: T012, T015 to T019
  - Read: `spec.md` -> SC-004
  - Test Scope: the eleven new scenarios and the unit tests of T015 to T019
  - 20 runs after Phase 4R, each with a failure: `research.md`, Decision 9
- [X] T021 1,200 starts that fail leave no mark, counted by hand on Linux with four trellises side by side
  - Dependencies: T012
  - Read: `spec.md` -> SC-001; `research.md` -> Decision 1
  - Before the repair 7 of 1,200, and 8 when counted again; after it 0 of 1,200
- [X] T022 Two versions of trellis work together, by hand on both systems
  - Dependencies: T012
  - Read: `spec.md` -> EC-003; `research.md` -> Decision 7
  - The program of `main` and this one, each running with the other installed over it, with room for the output and without: 8 of 8 as they should be

## Phase 4R: What an independent reading found before the pull request

**Goal**: The findings of a reviewer that was given the code and no conclusions are repaired in the round.

**Shared Must Read**: `spec.md` -> EC-004 to EC-007, FR-008; `research.md` -> Decisions 3 to 6

- [X] T029 [BDD-RED] Three scenarios and their rows: *the last words of a job that was cut off*; *the copying is slow*; *everything is asked to end*
  - Against the first repair: the first and the third red on Linux, all three on the Mac
- [X] T030 [BDD-GREEN] The Test Scope of Phase 4A is green with them
- [X] T031 [WITNESS] Words that are not the copying's own are no lost output (EC-007)
  - Test Scope: unit tests of `src/process.rs` (`listen`)
  - Falsifier: any words count
- [X] T032 [WITNESS] When the limit is reached, output is named as missing; until then nothing held that half of FR-008
  - Test Scope: unit tests of `src/process.rs` (`await_output`)
  - Falsifier: nothing is said when the limit is reached

## Phase 5: Delivery

- [X] T023 The README says what holds when a job's output cannot all be written
  - Read: `README.md` -> *What stays*, *Limits*
- [X] T024 `make check` is green on Linux, 5 times one after another
  - Read: `spec.md` -> NFR-001
  - 5 of 5 at `4ddecc1`, 2026-12-25: 48 unit tests, 99 scenarios, 337 steps each time; no copying process left
- [X] T025 `make check` is green on the Mac at the same commit, 5 times one after another
  - Read: `spec.md` -> NFR-001
  - 5 of 5 at `4ddecc1`, the same counts. What came after that commit are documents only
- [X] T026 The scan for private names, secret shapes, home paths and e-mail addresses over the round's branch finds nothing
  - Read: `STATUS.md` -> T10
- [X] T027 The round's pull request is open — pull request #15

## Pre-Delivery Inventory & Coverage Cross-Reference

### 1. Pre-Delivery Orphan Coverage Sweep

- `truth-delta.md`: 2 `MODIFY` rows of the tech stack → T012 (*Output of a job*), T001 (*Helper of the stand-ins*); 2 `MODIFY` rows of the data model → T012, T019; 1 `MODIFY` row of a feature → T012, T013; 3 `ADD` rows with 9 DSL sentences → T003 to T010, T028; 2 `NOOP` rows → none.
- `research.md`: Decision 1 → T012, T021; 2 → T012, T015; 3 → T012, T017; 4 → T012, T016; 5 → T012; 6 → T012, T019; 7 → T012, T022; 8 → T001, T002.
- Orphaned artifacts: 0.

### 2. Claim→Witness Ledger

| Claim ID | Source Spec / Truth Anchor | Claimed Effect (Atomic Effect Claim) | Witness Type | Bound Task / Decision Record | Discriminating Falsifier | Status |
|---|---|---|---|---|---|---|
| CLM-001 | FR-001; data model, the note on the mark | a mark of an earlier start is not in the report of a new job | `[BDD-GREEN]`: *a start that failed had left its mark* | T012, T020 | a new log keeps an old mark | proven |
| CLM-002 | FR-002, SC-001 | a start that failed leaves no mark, however late its copying begins | `[WITNESS]`: unit test of `copy_into`; and a count by hand | T015, T021 | a mark is left whatever the reason | proven |
| CLM-003 | FR-003, SC-002; techstack *Output of a job* | output that does not fit into the log is named as missing, with the reason, with a mark and without one | `[BDD-GREEN]`: *the output file cannot grow any more*; *nothing can be noted beside the output file either* | T012, T020 | trellis does not listen to the copying process | proven |
| CLM-004 | FR-004 | no empty brackets | `[WITNESS]`: unit test of `src/wake.rs` | T018 | the brackets are always written | proven |
| CLM-005 | FR-005 | a job whose output nobody copies any more goes on to its end | `[BDD-GREEN]`: *a job that prints more than a pipe holds* | T012, T020 | the pipe is not read on | proven |
| CLM-006 | FR-005 | and its report says that output is missing | `[BDD-GREEN]`: *nobody copies the output any more*; `[WITNESS]`: unit tests of `listen` | T012, T017 | how the copying process ended is not looked at | proven |
| CLM-007 | FR-006; data model, `jobs.incomplete` | that output is missing is still known at the next start, also when the job was cut off | `[BDD-GREEN]`: *trellis was killed while the job was running*; `[WITNESS]`: unit tests of `src/state.rs` and `src/wake.rs` | T012, T019 | the reason is handed over only at the end of the job, or kept only then; the field is not kept | proven |
| CLM-008 | FR-007, SC-003 | the end of a job is told within 5 seconds, although its log is full and a process holds its output open | `[BDD-GREEN]`: *a job that starts a server while the disk is full* | T012, T020 | what is told does not end the waiting | proven |
| CLM-009 | FR-008, EC-001 | when nothing answers, the end of the job is told after the limit, and output is named as missing | `[WITNESS]`: unit test of `await_output` | T016 | no limit | proven |
| CLM-010 | FR-009, EC-002 | a job whose output can all be written is reported as before, also with a process left behind | `[REGRESSION]`: all 8 features; `[WITNESS]`: unit test of `await_output` | T014, T016 | the end of the copying process is waited for in every case | proven |
| CLM-011 | EC-003 | a job keeps its output when another version of trellis was installed over the running one | `[REGRESSION]`: *a new version is installed while the conversation is open*, for one version; by hand for two | T014, T022 | `copy-output` gets another meaning | proven |
| CLM-012 | SC-004 | each repair matters | `[WITNESS]`: runs, each with one repair undone | T020 | a check that passes without its repair | proven |
| CLM-014 | EC-004 | last words reach the log when everything is asked to end at once | `[BDD-GREEN]`: *everything is asked to end* | T030, T020 | the copying ends when it is asked to | proven |
| CLM-015 | EC-005 | an ending trellis keeps that last words were lost | `[BDD-GREEN]`: *the last words of a job that was cut off* | T030, T020 | an ending trellis does not listen | proven |
| CLM-016 | EC-006 | a report waits for slow output while nobody can add to it | `[BDD-GREEN]`: *the copying is slow* | T030, T020 | the size is asked also when nobody can write — on macOS only | proven on macOS; on Linux the scenario cannot fail |
| CLM-017 | EC-007 | other words do not count as lost output | `[WITNESS]`: unit test of `listen` | T031 | any words count | proven |
| CLM-013 | NFR-001 | the gate passes on macOS and on Linux | the gate on both | T024, T025 | a red run | proven |
