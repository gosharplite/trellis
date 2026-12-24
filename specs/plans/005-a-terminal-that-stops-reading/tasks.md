# Tasks: A terminal that stops reading

**Plan Package**: `specs/plans/005-a-terminal-that-stops-reading`

**Core Inputs**: `spec.md`, `plan.md`, `research.md`, `truth-delta.md`, `specs/truth/techstack.md`, `specs/truth/features/cli/**`

## Task Binding Contract

- Every development task corresponds to an `ADD` or a `MODIFY` of `truth-delta.md`, or to a Decision of `research.md`; the `NOOP` rows contribute no task.
- A task is checked off only after its own verification. Truth is referenced as `specs/truth/**`.

There is no Phase 1 (Setup): the round adds no technology and no package.

## Phase 2: Foundational

**Goal**: What every later step needs: a terminal that can stop reading.

- [X] T001 The harness can stop reading a scenario's terminal and go on later, and keeps more of what scrolled away
  - Read: `research.md` -> Decision 7
  - Only do: `tests/bdd/harness.rs` — `Term::reads`, and 12,000 lines of scrollback where there were 2,000
  - Do not: write a step; change how a terminal is closed

## Phase 3: Test Alignment & Implementation

**Goal**: Every sentence of this round has a step definition that runs. No product behaviour.

**DSL Reference**:

- Shared rows: `specs/truth/features/cli/dsl.md`. Module rows: `specs/truth/features/cli/{conversation,lifecycle}/dsl.md`.
- The column `cucumber Implementation Semantics` is the meaning of the step: `Invocation`, `Working state`, `Landing`, `Captured outputs`, `No-check` for Given and When; after `Must-check` the channels for Then.

**Markers**: `[BDD-RED]` — `ADD`; when done, the sentence runs and fails only by an assertion or missing product behaviour.

**Shared Must Read**: the DSL files above; `truth-delta.md` -> `/axb-dsl-refine`; `research.md` -> Decision 7

**Boundary**:

- One sentence per task; only the test layer.
- The tasks of one file run one after another. There is no Parallel Hint.

### `specs/truth/features/cli/dsl.md` → `tests/bdd/steps_shared.rs`

- [X] T002 [BDD-RED] `Given: a turn is running whose progress the terminal does not read`

### `specs/truth/features/cli/conversation/dsl.md` → `tests/bdd/steps_conversation.rs`

- [X] T003 [BDD-RED] `Given: the reply to "{prompt}" will have {lines} lines`
- [X] T004 [BDD-RED] `When: the operator sends the prompt "{prompt}" to a terminal that does not read for {seconds} seconds`
- [X] T005 [BDD-RED] `Then: the screen shows all {lines} lines of the reply, in their order`

### `specs/truth/features/cli/lifecycle/dsl.md` → `tests/bdd/steps_lifecycle.rs`

- [X] T006 [BDD-RED] `When: trellis is told to end`
- [X] T007 [BDD-RED] `Then: trellis ends within {seconds} seconds`

## Phase 4A: MODIFY Feature File - cli/conversation/showing-a-turn.feature

**Goal**: `Feature: Showing a turn` holds, with its new rule: a reply is shown whole.

**Shared Must Read**:

- `specs/truth/features/cli/conversation/showing-a-turn.feature` -> `Rule: a reply is shown whole, also when the terminal does not read for a while`
- `specs/truth/features/cli/conversation/dsl.md` -> the three rows the rule uses
- `truth-delta.md` -> the `MODIFY` of this feature; `research.md` -> Decisions 1, 2

**Boundary**:

- Touches `src/process.rs`: the readers of a turn and the timer for its last output. Not the screen: that is 4B.

**Test Scope**:

- `specs/truth/features/cli/conversation/showing-a-turn.feature`

- [X] T008 [BDD-GREEN] Make the Test Scope all green
- [X] T009 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4B: MODIFY Feature Files - cli/jobs/starting-a-job.feature, cli/lifecycle/ending-trellis.feature

**Goal**: Both features hold, each with its new rule: trellis goes on, and ends, while the terminal does not read.

**Shared Must Read**:

- `specs/truth/features/cli/jobs/starting-a-job.feature` -> `Rule: the background command is answered also when the terminal does not read`
- `specs/truth/features/cli/lifecycle/ending-trellis.feature` -> `Rule: trellis ends when it is told to, also when the terminal does not read`
- `specs/truth/features/cli/dsl.md`, `specs/truth/features/cli/lifecycle/dsl.md` -> the rows the rules use
- `truth-delta.md` -> the two `MODIFY` rows; `research.md` -> Decisions 3, 4, 5

**Boundary**:

- Touches `src/screen.rs` (the writing thread, `write_then`, the end) and `src/app.rs` (the event `Shown`).

**Test Scope**:

- `specs/truth/features/cli/jobs/starting-a-job.feature`
- `specs/truth/features/cli/lifecycle/ending-trellis.feature`

- [X] T010 [BDD-GREEN] Make the Test Scope all green
- [X] T011 [BDD-REFACTOR] Tidy what these features touched, with the Test Scope still green

## Phase 4C: Every other feature

**Goal**: With a terminal that reads, nothing is shown differently.

**Test Scope**:

- `specs/truth/features/cli/` — all 8 features

- [X] T012 [REGRESSION] The whole Test Scope is green

## Phase 4W: Witness Pins - what cannot be seen from outside

**Goal**: Each claim below has a test that turns red when its mechanism is broken.

**Shared Must Read**: `spec.md` -> FR-002, FR-003, FR-006, FR-007, EC-002; `research.md` -> Decisions 2, 4, 5, 6

**Boundary**: unit tests beside the code, and their scripts in `tests/support/turns/`; no change of behaviour.

- [X] T013 [WITNESS] A turn whose lines nobody takes is not ended with lines unread
  - Dependencies: T008
  - Read: `spec.md` -> FR-002
  - Test Scope: unit tests of `src/process.rs`
  - Falsifier: a reader that waits for room counts as silence
- [X] T014 [WITNESS] What a turn left behind cannot keep it open by writing on
  - Dependencies: T008
  - Read: `spec.md` -> FR-003
  - Test Scope: unit tests of `src/process.rs`
  - Falsifier: a turn is never ended while a reader is held back
- [X] T015 [WITNESS] A line counts as shown when the terminal has taken it, and nobody waits for that; the end waits for the terminal only so long
  - Dependencies: T010
  - Read: `spec.md` -> FR-006, FR-007, EC-002
  - Test Scope: unit tests of `src/screen.rs`
  - Falsifier: a line counts as shown when it is handed over
- [X] T016 [WITNESS] Each new scenario fails when its repair is taken away
  - Dependencies: T008, T010
  - Read: `research.md` -> Decision 6
  - Test Scope: the three new scenarios
  - Falsifier: the old timer with the new screen; the loop writing by itself; the end waiting without a limit

## Phase 5: Delivery

- [X] T017 The README says what a terminal that does not read does to a turn
  - Read: `README.md` -> *Limits*
- [X] T018 `make check` is green on the Mac, 10 times one after another
  - Read: `spec.md` -> NFR-001
  - 10 of 10 green, 2026-12-24: 33 unit tests, 80 scenarios, 272 steps each time.
  - Before the program was changed, with the new steps: 3 of 80 scenarios red, the three of this round, each with what the item's review had seen — `261 of 600 lines are on the screen`; `waited 10s for: the agent's command to return`; `waited 5s for: trellis to end`.
  - The unit tests take about 10 s where they took about 2 s: two of the new ones have to wait — one for the limit of 5 seconds, one for 2 seconds in which nobody takes a line.
- [ ] T019 `make check` is green on Linux on the same commit
  - Read: `spec.md` -> NFR-001; `STATUS.md` -> T7
  - **Not done in this session**: the round was done on the Mac. It is done on the Linux workstation, on this branch, before the pull request is merged — with the closeout's scan for private names, which the Mac cannot run. How much a pseudo-terminal keeps unread differs between the systems, so the three new scenarios are the ones to watch there.
- [X] T020 The built program with the real `tellme`: a short prompt and a long one still arrive and are answered on the screen
  - Read: `spec.md` -> FR-008
  - Run on the Mac after the change, with the installed `tellme` and a local stand-in for the provider, as in round 004: `say pineapple` and a paste of 300,000 bytes arrived whole and were answered on the screen; a paste of 1,048,577 bytes was refused. No model was called. The terminal read all the time: this run says that nothing ordinary broke, not that a pause is survived.
- [X] T021 The round's pull request is open — pull request #11

## Pre-Delivery Inventory & Coverage Cross-Reference

### 1. Pre-Delivery Orphan Coverage Sweep

- `truth-delta.md`: 1 `MODIFY` of the tech stack → T010, T015; 3 `MODIFY` rows of features → T008 to T011; 6 `ADD` DSL rows → T002 to T007; 3 `NOOP` rows → none.
- `research.md`: Decision 1 → T008, T010; 2 → T008, T013, T014; 3 → T010; 4 → T010, T015; 5 → T010, T015; 6 → T016; 7 → T001, T005.
- Orphaned artifacts: 0.

### 2. Claim→Witness Ledger

| Claim ID | Source Spec / Truth Anchor | Claimed Effect (Atomic Effect Claim) | Witness Type | Bound Task / Decision Record | Discriminating Falsifier | Status |
|---|---|---|---|---|---|---|
| CLM-001 | FR-001, SC-001 | every line of a reply is shown although the terminal did not read for 2 seconds | `[BDD-GREEN]`: *a terminal that reads nothing for two seconds* | T008, T016 | a reader that waits for room counts as silence | proven |
| CLM-002 | FR-002 | a turn is not ended while lines of it wait and none is taken | `[WITNESS]`: unit test of `src/process.rs` | T013 | the same | proven |
| CLM-003 | FR-003 | a writer left behind cannot keep a turn open beyond the limit | `[WITNESS]`: unit test of `src/process.rs` | T014 | a turn is never ended while a reader is held back | proven |
| CLM-004 | FR-004, SC-002, EC-004 | `trellis bg` is answered within 1 second while the terminal does not read | `[BDD-GREEN]`: *a terminal that reads nothing*, in `starting-a-job.feature` | T010, T016 | the loop writes to the terminal itself | proven |
| CLM-005 | FR-005, SC-003, EC-001 | trellis ends within 5 seconds while the terminal does not read, and ends what it started | `[BDD-GREEN]`: *a terminal that reads nothing*, in `ending-trellis.feature` | T010, T016 | the loop writes by itself; the end waits without a limit | proven |
| CLM-006 | FR-006; techstack *Writing to the terminal* | showing a line returns while the terminal takes nothing | `[WITNESS]`: unit test of `src/screen.rs` | T015 | write in the caller | proven |
| CLM-007 | FR-007; techstack *Writing to the terminal* | a line makes room only when the terminal has taken it | `[WITNESS]`: unit test of `src/screen.rs` | T015 | a line counts as shown when it is handed over | proven |
| CLM-008 | EC-002 | the end waits at most 2 seconds for the terminal | `[WITNESS]`: unit test of `src/screen.rs`; `[BDD-GREEN]` by its limit | T015, T010 | the end waits without a limit | proven |
| CLM-009 | EC-003, FR-008 | with a terminal that reads, or one that is gone, everything is as before | `[REGRESSION]`: all 8 features | T012 | a line out of order; a notice missing | proven |
| CLM-010 | SC-004 | each repair matters | `[WITNESS]`: five runs | T016 | a check that passes without its repair | proven |
| CLM-011 | NFR-001 | the gate passes on macOS and on Linux | the gate on both | T018, T019 | a red run | proven on macOS; **not proven** on Linux — T019 is open |
