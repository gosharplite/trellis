# Tasks: A gate that can be believed

**Plan Package**: `specs/plans/003-a-gate-that-can-be-believed`

**Core Inputs**: `spec.md`, `plan.md`, `research.md`, `truth-delta.md`, `specs/truth/techstack.md`, `specs/truth/features/cli/**`

## Task Binding Contract

- Every development task corresponds to a `MODIFY` of `truth-delta.md` or to a Decision of `research.md`; the `NOOP` rows contribute no task.
- No task changes a line of the program: under `src/` only the unit test of `src/process.rs` is touched.
- A task is checked off only after its own verification. Truth is referenced as `specs/truth/**`.

There is no Phase 1 (Setup) and no Phase 2 (Foundational): the round adds no technology, no package and no shared part.

## Phase 3: Test Alignment & Implementation

**Goal**: The step of every sentence this round touches does what its DSL row says. No product behaviour.

**DSL Reference**:

- Module rows: `specs/truth/features/cli/lifecycle/dsl.md`.
- The column `cucumber Implementation Semantics` is the meaning of the step: `Invocation`, `Working state`, `Landing`, `Captured outputs`, `No-check` for Given and When; after `Must-check` the channels for Then.

**Markers**: `[BDD-ALIGN]` — the row is a `MODIFY`; when done, the step does what the row says.

**Shared Must Read**: the DSL file above; `truth-delta.md` -> `/axb-dsl-refine`; `research.md` -> Decision 3

**Boundary**:

- One sentence per task; only the test layer (`tests/bdd/steps_lifecycle.rs`). There is no Parallel Hint: one file.

### `specs/truth/features/cli/lifecycle/dsl.md` → `tests/bdd/steps_lifecycle.rs`

- [X] T001 [BDD-ALIGN] `Given: a turn is running that prints without end` — after the screen shows the output, the step waits up to 10 s until the number of the printing process is written down
- [X] T002 [BDD-ALIGN] `Then: within {seconds} seconds nothing that trellis started is still running` — the step already asks for at least 3 recorded processes; read against the changed row, nothing to change

## Phase 4A: MODIFY of how a check waits - cli/lifecycle/ending-trellis.feature

**Goal**: `Feature: Ending trellis` holds in every run; it is not changed.

**Shared Must Read**:

- `specs/truth/features/cli/lifecycle/ending-trellis.feature` -> `Rule: a turn that never stops writing does not hold up the end`
- `specs/truth/features/cli/lifecycle/dsl.md` -> the two rows of Phase 3
- `research.md` -> Decisions 3, 4

**Boundary**:

- Touches nothing beyond T001. Not `src/`, not a feature file.

**Test Scope**:

- `specs/truth/features/cli/lifecycle/ending-trellis.feature`

- [X] T003 [BDD-GREEN] Make the Test Scope all green
- [X] T004 [BDD-REFACTOR] Tidy what this phase touched, with the Test Scope still green

## Phase 4W: Witness Pins - what cannot be seen from outside

**Goal**: The unit test of a turn that writes faster than the screen shows waits for what it started, and is as sharp as before.

**Shared Must Read**: `specs/truth/techstack.md` -> `Testing & Verification`, the row *Patience of a check*; `spec.md` -> FR-001, FR-004, EC-001; `research.md` -> Decisions 1, 2, 4

**Boundary**: the unit test in `src/process.rs`; no line of the program.

- [X] T005 [WITNESS] The test waits up to 10 s for the first line of the turn, and 300 ms for a silence
  - Dependencies: none
  - Read: `research.md` -> Decision 2
  - Test Scope: `process::tests::a_turn_that_writes_without_end_waits_for_the_screen`
  - Falsifier: a turn that sleeps 1 s before it writes — the test as it was fails with `left: 0, right: 256`, the repaired one passes
- [X] T006 [WITNESS] A turn that never writes fails the test with a message of its own
  - Dependencies: T005
  - Read: `spec.md` -> EC-001
  - Test Scope: the same test
  - Falsifier: a turn that writes nothing → `no line came from the turn`
- [X] T007 [WITNESS] The test still holds trellis to its limit of waiting lines
  - Dependencies: T005
  - Read: `spec.md` -> FR-004
  - Test Scope: the same test
  - Falsifier: the limit doubled → `left: 512`; the readers not waiting for the screen → `left: 1001`
- [X] T008 [WITNESS] The repaired scenario is as sharp as before, and its failure can be brought about
  - Dependencies: T001, T003
  - Read: `spec.md` -> FR-002, FR-005, EC-002; `research.md` -> Decisions 3, 4
  - Test Scope: the scenario *a tool that prints without end*
  - Falsifier: the number written half a second late and the Given as it was → `too few processes were recorded`; the number never written → the Given fails; a process trellis cannot find → the Then fails

## Phase 5: Delivery

- [X] T009 `make check` is green on the Mac 20 times one after another, and not slower than before
  - Read: `spec.md` -> SC-001, NFR-001
  - 20 of 20 green, 2026-12-24: each time 25 unit tests and 72 of 72 scenarios. The unit tests took 1.59 s on average, 1.76 s at most; before the round 1.6 to 1.8 s.
  - **What this does not show:** the 20 runs fell into a quiet time. The burst of slow starts that made the gate red did not come back while this round was done, so the repaired test has not been seen to pass *through* one. What stands for it is the run with a turn made slow on purpose (T005).
- [ ] T010 `make check` is green on Linux on the same commit
  - Read: `spec.md` -> SC-002; `STATUS.md` -> T5
  - **Not done in this session**: the round was done on the Mac. It is done on the Linux workstation, on this branch, before the pull request is merged — with the closeout's scan for private names, which the Mac cannot run. A failure there reopens the round.
- [X] T011 The round's pull request is open — pull request #7

## Pre-Delivery Inventory & Coverage Cross-Reference

### 1. Pre-Delivery Orphan Coverage Sweep

- `truth-delta.md`: 1 `MODIFY` of the tech stack → T001, T005; 2 `MODIFY` rows of the lifecycle DSL → T001, T002; 4 `NOOP` rows → none.
- `research.md`: Decision 1 → T005, T006 (the test now tells late from absent); 2 → T005 to T007; 3 → T001, T002; 4 → T005 to T008.
- Orphaned artifacts: 0.

### 2. Claim→Witness Ledger

| Claim ID | Source Spec / Truth Anchor | Claimed Effect (Atomic Effect Claim) | Witness Type | Bound Task / Decision Record | Discriminating Falsifier | Status |
|---|---|---|---|---|---|---|
| CLM-001 | FR-001; techstack *Patience of a check* | a slow start of a turn does not fail the unit test | `[WITNESS]`: the unit test | T005 | a turn that sleeps 1 s before it writes | proven |
| CLM-002 | EC-001 | a turn that never writes fails it, with its own message | `[WITNESS]`: the unit test | T006 | a turn that writes nothing | proven |
| CLM-003 | FR-004 | exactly the limit of lines waits, and exactly one more after one was shown | `[WITNESS]`: the unit test | T007 | the limit doubled; the readers not waiting | proven |
| CLM-004 | FR-002; lifecycle DSL, the Given row | the number of the printing process is written down before the scenario goes on | `[BDD-GREEN]`: *a tool that prints without end* | T001, T003, T008 | the number written half a second late, the Given as it was | proven |
| CLM-005 | EC-002 | a number that is never written fails the Given, by name | `[BDD-GREEN]`: the same scenario | T001, T008 | the writing taken away | proven |
| CLM-006 | FR-005; lifecycle DSL, the Then row | every started process is counted, and one that outlives trellis fails the check | `[BDD-GREEN]`: the same scenario | T002, T008 | a process in a session of its own, without a parent | proven |
| CLM-007 | FR-003, SC-001 | the gate is green on the Mac 20 times one after another | 20 runs | T009 | a red run | proven — in a quiet time; see T009 |
| CLM-008 | FR-003, SC-002 | the gate is green on Linux, same commit | the gate on Linux | T010 | a red run | **not proven** — T010 is open |
| CLM-009 | FR-006 | no feature file changes | `git diff --stat main -- 'specs/truth/features/**/*.feature'` reads 0 files | T011 | a changed step sentence | proven |
| CLM-010 | FR-007, SC-003 | each failure has its cause and the run that shows it | `research.md`, Decisions 1, 3, 4 | T005, T008 | — | proven for F3; for the unit test the failure is brought about and repaired, what made a start slow that evening is not found (`research.md`, Decision 1) |
| CLM-011 | NFR-001 | the gate is not slower by more than 2 s | the times of T009 against those before | T009 | a slower gate | proven |
| CLM-012 | SC-004 | with its rule broken, each check fails | `[WITNESS]`: three runs | T007, T008 | a check that passes with its rule broken | proven |
