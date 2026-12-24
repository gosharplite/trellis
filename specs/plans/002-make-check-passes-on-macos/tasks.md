# Tasks: `make check` passes on macOS

**Plan Package**: `specs/plans/002-make-check-passes-on-macos`

**Core Inputs**: `spec.md`, `plan.md`, `research.md`, `truth-delta.md`, `specs/truth/techstack.md`, `specs/truth/features/cli/**`

## Task Binding Contract

- Every development task corresponds to a `MODIFY` of `truth-delta.md` or to a Decision of `research.md`; the `NOOP` rows contribute no task.
- No task touches `src/`: this round changes no behaviour of trellis.
- A task is checked off only after its own verification. Truth is referenced as `specs/truth/**`.

There is no Phase 1 (Setup): the round adds no technology and no package.

## Phase 2: Foundational

**Goal**: What the repaired steps and stand-ins need: the helper.

- [X] T001 The test program is also the helper of the stand-ins
  - Read: `specs/truth/techstack.md` -> `Testing & Verification`, the row *Helper of the stand-ins*; `research.md` -> Decision 3
  - Only do: `tests/bdd.rs` asks first whether it was called as `standin`; `tests/bdd/harness.rs` holds `detach` (a session of its own, then becomes the program) and `now` (microseconds), and puts the path of the test program into `STANDIN_HELPER` for every check
  - Do not: use the helper in a step or a stand-in (Phases 3 and 4); change the search path of the checks

## Phase 3: Test Alignment & Implementation

**Goal**: The step of every sentence this round touches does what its DSL row says, on both systems. No product behaviour.

**DSL Reference**:

- Module rows: `specs/truth/features/cli/jobs/dsl.md`, `specs/truth/features/cli/conversation/dsl.md`.
- The column `cucumber Implementation Semantics` is the meaning of the step: `Invocation`, `Working state`, `Landing`, `Captured outputs`, `No-check` for Given and When; after `Must-check` the channels for Then.

**Markers**: `[BDD-ALIGN]` — the row is a `MODIFY`, or its step is carried out by other means; when done, the step does what the row says on macOS and on Linux. `[BDD-RED]` — the step asserts something new and fails until its Feature phase.

**Shared Must Read**: the DSL files above; `truth-delta.md` -> `/axb-dsl-refine`; `research.md` -> Decisions 3, 6, 7

**Boundary**:

- One sentence per task; only the test layer (`tests/bdd/steps_*.rs`).
- The tasks of one module share one file, so they run one after another. There is no Parallel Hint.

### `specs/truth/features/cli/jobs/dsl.md` → `tests/bdd/steps_jobs.rs`

- [X] T002 [BDD-RED] `Then: the agent gets the number {number} within {seconds} second, while the job is still running` — a time of 0 fails with `the time was not measured`
- [X] T003 [BDD-ALIGN] `When: the agent, in the folder "{folder}" with "{name}" set to "{value}", puts a command in the background that prints both` — the command prints `pwd -P`
- [X] T004 [BDD-ALIGN] `Then: the output of job {number} names the folder "{folder}" and "{value}"` — the step already compares with the resolved path; read against the changed row, nothing to change

### `specs/truth/features/cli/conversation/dsl.md` → `tests/bdd/steps_conversation.rs`

- [X] T005 [BDD-ALIGN] `Given: the turn for "{prompt}" will leave a process behind that keeps its output open` — the process is started through the helper's `detach`, not with the command `setsid`

## Phase 4A: Checks carried out alike on both systems - the stand-ins

**Goal**: All eight features hold on macOS; none is changed.

**Shared Must Read**:

- `specs/truth/features/cli/**` -> every feature; `specs/truth/techstack.md` -> `Testing & Verification`
- `research.md` -> Decisions 2, 4, 5, 7

**Boundary**:

- Touches `tests/support/tellme` and `tests/support/job`. Not `src/`, not a feature file.

**Test Scope**:

- `specs/truth/features/cli/` — all 8 features, 72 scenarios

- [X] T006 The stand-in for `tellme` writes `end <n>` into the record of turns with a program of its own
  - Read: `research.md` -> Decision 4; `spec.md` -> FR-004, EC-004
- [X] T007 The job stand-in gives its helper processes up (`disown -a`) before it ends them
  - Read: `research.md` -> Decision 5; `spec.md` -> FR-004, EC-002
- [X] T008 The stand-in for `tellme` takes the time from the helper where the shell has none
  - Read: `research.md` -> Decision 7; `spec.md` -> FR-005, EC-005
- [X] T009 [BDD-GREEN] Make the Test Scope all green on macOS
- [X] T010 [BDD-REFACTOR] Tidy what this phase touched, with the Test Scope still green

## Phase 4W: Witness Pins - each repair matters

**Goal**: Each repair is seen to be the reason its check passes.

**Shared Must Read**: `research.md` -> Decision 8; `spec.md` -> SC-003

**Boundary**: runs only; every change made for a run is taken back.

- [X] T011 [WITNESS] With one repair taken away, its scenario fails on macOS — five runs
  - Dependencies: T001 to T009
  - Read: `research.md` -> Decision 8
  - Test Scope: the scenarios *the agent forgot a helper*, *a thousand lines*, *a prepared shed*, *trellis was killed in the moment it started the job*, *a job that runs long*
  - Falsifier: a scenario that still passes without its repair

## Phase 4R: What the reviews of the pull request found

**Goal**: The findings of the two reviews of pull request #5 (one run on the Mac, one on Linux) are answered on this branch.

**Shared Must Read**: the two reviews of pull request #5; `specs/truth/features/cli/conversation/dsl.md` -> `Then: the turn ends although the process is still there`

**Boundary**: the test layer and this package; not `src/`, not a feature file.

- [X] T016 [BDD-ALIGN] `Then: the turn ends although the process is still there` — the step also waits until the process leads a session of its own
  - Found by the review on Linux: with `setsid()` taken out of the helper, or with a plain `sleep 60 &`, the scenario still passed; the claim "in a session of its own" had no witness
  - Falsifier, run on the Mac: `setsid()` taken out of the helper → `waited 5s for: a session of its own`
- [X] T017 The helper says when `detach` cannot work
  - Found by the review on the Mac: under a shell with job control on (`set -m`) `detach` leads its process group and is refused a session
  - The doc comment says so, and the message of the failure names job control. It does not fork first, as the command `setsid` does: the process number the caller wrote down would then be the wrong one
- [X] T018 The records: T014 and the ledger brought up to date; the heading that stood twice in `truth-delta.md` removed

## Phase 5: Delivery

- [X] T012 The README names the systems the gate passes on
  - Read: `spec.md` -> FR-007; `README.md` -> *Using it*
- [X] T013 `make check` is green on macOS, and the features pass 3 times in a row
  - Read: `spec.md` -> SC-001, SC-004
- [X] T014 `make check` is green on Linux on the same commit
  - Read: `spec.md` -> SC-002, FR-001; `STATUS.md` -> T4
  - Not done by the session that did the round: the Mac has no Linux to run the gate on. Done by the reviewing session on the Linux workstation, at `5b65c37`, and written down in its review of pull request #5: `make check` exit 0 twice, 72 of 72 scenarios; the features 10 more times, 0 failures; the scan for private names over the 641 added lines and the commit messages, 0 matches over 13 patterns.
  - The commits of Phase 4R came after that run. Of them only T016 changes what runs, by one assertion; the reviewer had tried that assertion on Linux before proposing it. The gate was not run again on Linux at the last commit.
- [X] T015 The round's pull request is open — pull request #5

## Pre-Delivery Inventory & Coverage Cross-Reference

### 1. Pre-Delivery Orphan Coverage Sweep

- `truth-delta.md`: 1 `MODIFY` of the tech stack → T001, T006 to T008, T013, T014; 3 `MODIFY` rows of the jobs DSL → T002 to T004; 1 `MODIFY` row of the conversation DSL → T016; 4 `NOOP` rows → none.
- `research.md`: Decision 1 → the Task Binding Contract (no task touches `src/`); 2 → T006 to T008; 3 → T001, T005; 4 → T006; 5 → T007; 6 → T003, T004; 7 → T002, T008; 8 → T011.
- Orphaned artifacts: 0.

### 2. Claim→Witness Ledger

| Claim ID | Source Spec / Truth Anchor | Claimed Effect (Atomic Effect Claim) | Witness Type | Bound Task / Decision Record | Discriminating Falsifier | Status |
|---|---|---|---|---|---|---|
| CLM-001 | FR-001, SC-001, NFR-001; techstack *Systems of the gate* | every scenario passes on macOS | `[BDD-GREEN]`: the gate on macOS | T009, T013 | any one repair taken away | proven |
| CLM-002 | FR-001, SC-002; techstack *Systems of the gate* | every scenario passes on Linux, same commit | `[BDD-GREEN]`: the gate on Linux | T014 | a repair that only macOS can run | proven — by the reviewing session, at `5b65c37` |
| CLM-003 | FR-002, EC-001; techstack *Helper of the stand-ins* | a process in a session of its own without the command `setsid` | `[BDD-GREEN]`: *the agent forgot a helper* | T005, T011, T016 | take `setsid()` out of the helper | proven |
| CLM-004 | FR-002, FR-004, EC-002; techstack *Shell of the stand-ins* | the job's file holds only the job's lines under `bash` 3.2 | `[BDD-GREEN]`: *a thousand lines* | T007, T011 | leave out `disown -a` | proven |
| CLM-005 | FR-003, EC-003; jobs DSL, two rows | the job's folder is found behind a symbolic link | `[BDD-GREEN]`: *a prepared shed* | T003, T004, T011 | print `pwd` | proven |
| CLM-006 | FR-004, EC-004 | the record of turns holds starts and ends only | `[BDD-GREEN]`: *trellis was killed in the moment it started the job* | T006, T011 | write `end <n>` with the shell's `echo` | proven |
| CLM-007 | FR-005, EC-005; techstack *Helper of the stand-ins* | the time of `trellis bg` is measured under `bash` 3.2 | `[BDD-GREEN]`: *a job that runs long* | T008, T011 | let the helper's time be 0 | proven |
| CLM-008 | FR-006; jobs DSL, one row | a time of 0 fails the check | `[BDD-GREEN]`: *a job that runs long*, red before T008 | T002, T011 | take the assertion away: the scenario passes with no time | proven |
| CLM-009 | FR-007 | the README names macOS and Linux as tested | reading, bound to CLM-001 and CLM-002 | T012 | the README names a system whose gate is red | proven |
| CLM-010 | FR-008 | no feature file changes | `git diff --stat main -- 'specs/truth/features/**/*.feature'` reads 0 files | T015 | a changed step sentence | proven |
| CLM-011 | SC-003 | each repair matters | `[WITNESS]`: five runs | T011 | a scenario that passes without its repair | proven |
| CLM-012 | SC-004 | no scenario fails in 3 runs in a row | three runs on macOS | T013 | a run with a failure | proven |
