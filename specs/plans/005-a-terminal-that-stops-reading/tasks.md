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

## Phase 4R: What the review of the pull request found

**Goal**: The findings of the review of pull request #11, run on Linux, are answered on this branch.

**Shared Must Read**: the review in the comments of pull request #11; `spec.md` -> FR-001, FR-009; `research.md` -> Decision 2

**Boundary**: `src/process.rs` and its unit tests, the harness and one scenario, the README.

- [X] T022 [BDD-RED] `When: the operator sends the prompt "{prompt}" to a terminal that reads {pace} bytes a second`, and a second example in `showing-a-turn.feature`
  - Found by the review: a terminal that reads slowly and never stops still lost the end of a long reply — the limit for what a turn left behind ran out over the turn's own lines
  - The harness can read a terminal at so many bytes a second. Red on the Mac with the form first delivered: `436 of 600 lines are on the screen`
- [X] T023 [BDD-GREEN] The limit begins when the turn's own output has been passed on
  - Read: `research.md` -> Decision 2; `spec.md` -> FR-009
  - Each pipe of a turn is counted in bytes; what the pipes hold when the process ends is asked of the system
  - Test Scope: `specs/truth/features/cli/conversation/showing-a-turn.feature`, and all 8 features
- [X] T024 [WITNESS] A turn whose lines are taken slowly is not ended before its last line
  - Test Scope: unit tests of `src/process.rs`
  - Falsifier: the limit runs from the end of the process → `left: 499, right: 600`. And the other way round, for the test of T014: the limit never runs while lines are passed on → `the turn was kept open by what it left behind`
- [X] T025 The short race of the review is closed: a reader raises the count of lines before it stops being held back, and the deciding thread reads "held back" first
  - Found by reading, not seen to happen; no test brings it about
- [X] T026 The unit tests have a limit of 1 second for what a turn left behind, where the program has 5
  - Three of them wait for that limit. The scenarios run the built program with the real one. The test of T014 leaves behind a writer of long lines, so that a full pipe is a few hundred lines on either system
- [X] T027 The README's new sentence names a slow terminal too, and its lines are no longer than the others

## Phase 5: Delivery

- [X] T017 The README says what a terminal that does not read does to a turn
  - Read: `README.md` -> *Limits*
- [X] T018 `make check` is green on the Mac, 10 times one after another
  - Read: `spec.md` -> NFR-001
  - 10 of 10 green, 2026-12-24: 33 unit tests, 80 scenarios, 272 steps each time.
  - Again after Phase 4R, at the last commit of the program: 10 of 10 green — 34 unit tests, 81 scenarios, 275 steps each time.
  - Before the program was changed, with the new steps: 3 of 80 scenarios red, the three of this round, each with what the item's review had seen — `261 of 600 lines are on the screen`; `waited 10s for: the agent's command to return`; `waited 5s for: trellis to end`.
  - The unit tests take about 10 s where they took about 2 s: two of the new ones have to wait — one for the limit of 5 seconds, one for 2 seconds in which nobody takes a line.
- [X] T019 `make check` is green on Linux on the same commit
  - Read: `spec.md` -> NFR-001; `STATUS.md` -> T7
  - Not done by the session that did the round: it was done on the Mac. Done by the reviewing session on the Linux workstation, at `e76b60f`, and written down in its review of pull request #11: `make check` green — 33 unit tests, 80 scenarios, 272 steps — and the features 3 more times; red first there too, the three scenarios of the round against the program of `main`; the scan for private names over 1,008 added lines, 0 matches over 13 patterns.
  - Phase 4R came after that run and changes the program again. The gate has to be run again on Linux at the last commit before the merge; that is not done yet.
- [X] T020 The built program with the real `tellme`: a short prompt and a long one still arrive and are answered on the screen
  - Read: `spec.md` -> FR-008
  - Run on the Mac after the change, with the installed `tellme` and a local stand-in for the provider, as in round 004: `say pineapple` and a paste of 300,000 bytes arrived whole and were answered on the screen; a paste of 1,048,577 bytes was refused. No model was called. The terminal read all the time: this run says that nothing ordinary broke, not that a pause is survived.
- [X] T021 The round's pull request is open — pull request #11

## Pre-Delivery Inventory & Coverage Cross-Reference

### 1. Pre-Delivery Orphan Coverage Sweep

- `truth-delta.md`: 1 `MODIFY` of the tech stack → T010, T015; 3 `MODIFY` rows of features → T008 to T011, T022, T023; 7 `ADD` DSL rows → T002 to T007, T022; 3 `NOOP` rows → none.
- `research.md`: Decision 1 → T008, T010; 2 → T008, T013, T014; 3 → T010; 4 → T010, T015; 5 → T010, T015; 6 → T016; 7 → T001, T005.
- Orphaned artifacts: 0.

### 2. Claim→Witness Ledger

| Claim ID | Source Spec / Truth Anchor | Claimed Effect (Atomic Effect Claim) | Witness Type | Bound Task / Decision Record | Discriminating Falsifier | Status |
|---|---|---|---|---|---|---|
| CLM-001 | FR-001, SC-001 | every line of a reply is shown although the terminal did not read for 2 seconds | `[BDD-GREEN]`: *a terminal that reads nothing for two seconds* | T008, T016 | a reader that waits for room counts as silence | proven |
| CLM-002 | FR-002 | a turn is not ended while lines of it wait and none is taken | `[WITNESS]`: unit test of `src/process.rs` | T013 | the same | proven |
| CLM-003 | FR-003 | a writer left behind cannot keep a turn open beyond the limit | `[WITNESS]`: unit test of `src/process.rs` | T014, T024 | a turn is never ended while a reader is held back; the limit never runs while lines are passed on | proven |
| CLM-004 | FR-004, SC-002, EC-004 | `trellis bg` is answered within 1 second while the terminal does not read | `[BDD-GREEN]`: *a terminal that reads nothing*, in `starting-a-job.feature` | T010, T016 | the loop writes to the terminal itself | proven |
| CLM-005 | FR-005, SC-003, EC-001 | trellis ends within 5 seconds while the terminal does not read, and ends what it started | `[BDD-GREEN]`: *a terminal that reads nothing*, in `ending-trellis.feature` | T010, T016 | the loop writes by itself; the end waits without a limit | proven |
| CLM-006 | FR-006; techstack *Writing to the terminal* | showing a line returns while the terminal takes nothing | `[WITNESS]`: unit test of `src/screen.rs` | T015 | write in the caller | proven |
| CLM-007 | FR-007; techstack *Writing to the terminal* | a line makes room only when the terminal has taken it | `[WITNESS]`: unit test of `src/screen.rs` | T015 | a line counts as shown when it is handed over | proven |
| CLM-008 | EC-002 | the end waits at most 2 seconds for the terminal | `[WITNESS]`: unit test of `src/screen.rs`; `[BDD-GREEN]` by its limit | T015, T010 | the end waits without a limit | proven |
| CLM-009 | EC-003, FR-008 | with a terminal that reads, or one that is gone, everything is as before | `[REGRESSION]`: all 8 features | T012 | a line out of order; a notice missing | proven |
| CLM-010 | SC-004 | each repair matters | `[WITNESS]`: five runs | T016 | a check that passes without its repair | proven |
| CLM-012 | FR-001, FR-009, SC-005 | every line of a reply is shown although the terminal reads slowly all the time | `[BDD-GREEN]`: *a terminal that reads slowly all the time*; `[WITNESS]`: unit test of `src/process.rs` | T022, T023, T024 | the limit runs from the end of the process | proven |
| CLM-011 | NFR-001 | the gate passes on macOS and on Linux | the gate on both | T018, T019 | a red run | proven on macOS; on Linux proven at `e76b60f` by the reviewing session, to be run again at the last commit (T019) |
