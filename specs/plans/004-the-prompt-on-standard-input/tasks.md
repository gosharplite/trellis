# Tasks: The prompt on standard input

**Plan Package**: `specs/plans/004-the-prompt-on-standard-input`

**Core Inputs**: `spec.md`, `plan.md`, `research.md`, `truth-delta.md`, `ui/**`, `specs/truth/techstack.md`, `specs/truth/features/cli/**`

## Task Binding Contract

- Every development task corresponds to an `ADD` or a `MODIFY` of `truth-delta.md`, or to a Decision of `research.md`; the `NOOP` rows contribute no task.
- A task is checked off only after its own verification. Truth is referenced as `specs/truth/**`.

There is no Phase 1 (Setup): the round adds no technology and no package.

## Phase 2: Foundational

**Goal**: What every later step needs: a stand-in that takes a prompt as `tellme` does, and the parts of the harness for a long text.

- [X] T001 The stand-in for `tellme` takes exactly `tellme -r` and reads the prompt from standard input
  - Read: `specs/truth/techstack.md` -> `Testing & Verification`, the row *Agent program in tests*; `research.md` -> Decisions 1, 3, 6
  - Only do: `tests/support/tellme` — the one accepted call; the prompt recorded byte for byte; every other call noted as refused; a long prompt named by its size in the reply
  - Do not: cut the prompt at the limit; change what a scenario's script or a held run does
- [X] T002 The harness makes a long text, compares two, and reads the command line of a run
  - Read: `research.md` -> Decision 7
  - Only do: `tests/bdd/harness.rs` — `long_text`, `assert_same_text`, `command_line`, and the place for the pasted text
  - Do not: write a step

## Phase 3: Test Alignment & Implementation

**Goal**: Every sentence of this round has a step definition that runs. No product behaviour.

**DSL Reference**:

- Shared rows: `specs/truth/features/cli/dsl.md`. Module rows: `specs/truth/features/cli/conversation/dsl.md`.
- The column `cucumber Implementation Semantics` is the meaning of the step: `Invocation`, `Working state`, `Landing`, `Captured outputs`, `No-check` for Given and When; after `Must-check` the channels for Then.

**Markers**: `[BDD-RED]` — `ADD`; when done, the sentence runs and fails only by an assertion or missing product behaviour. `[BDD-ALIGN]` — the row moved; its step moves with it and does the same.

**Shared Must Read**: the DSL files above; `truth-delta.md` -> `/axb-dsl-refine`

**Boundary**:

- One sentence per task; only the test layer.
- The tasks of one file run one after another. There is no Parallel Hint.

### `specs/truth/features/cli/dsl.md` → `tests/bdd/steps_shared.rs`

- [X] T003 [BDD-ALIGN] `Given: a turn is running for the report of job {number}` — moved from `tests/bdd/steps_queue.rs`, unchanged
- [X] T004 [BDD-RED] `Then: the command line of the running turn does not hold "{text}"`

### `specs/truth/features/cli/conversation/dsl.md` → `tests/bdd/steps_conversation.rs`

- [X] T005 [BDD-RED] `Given: a pasted text of {length} characters was not sent because it is too long`
- [X] T006 [BDD-RED] `When: the operator pastes a text of {length} characters and sends it`
- [X] T007 [BDD-RED] `When: the operator deletes the last character and sends the line`
- [X] T008 [BDD-RED] `Then: one turn runs with exactly the pasted text`
- [X] T009 [BDD-RED] `Then: one turn runs with exactly the first {length} characters of the pasted text`
- [X] T010 [BDD-RED] `Then: the input line still holds the end of the pasted text`

## Phase 4A: MODIFY Feature File - cli/conversation/sending-a-prompt.feature

**Goal**: `Feature: Sending a prompt` holds, with its three new rules.

**Shared Must Read**:

- `specs/truth/features/cli/conversation/sending-a-prompt.feature` -> `Feature: Sending a prompt`
- `specs/truth/features/cli/conversation/dsl.md`, `specs/truth/features/cli/dsl.md` -> the rows the feature uses
- `truth-delta.md` -> the `MODIFY` of this feature; `research.md` -> Decisions 1, 2, 4; `ui/ui-plan.md` -> `The notice`

**Boundary**:

- Touches `src/process.rs` (`start_turn`, the limit), `src/app.rs` (Enter, the notice), `src/input.rs` (the size), `src/text.rs` (a number with its thousands apart).

**Test Scope**:

- `specs/truth/features/cli/conversation/sending-a-prompt.feature`

- [X] T011 [BDD-GREEN] Make the Test Scope all green
- [X] T012 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4B: MODIFY Feature File - cli/jobs/reporting-a-job.feature

**Goal**: `Feature: Reporting a job` holds, with its new rule.

**Shared Must Read**:

- `specs/truth/features/cli/jobs/reporting-a-job.feature` -> `Rule: a wake prompt cannot be read in the list of processes`
- `specs/truth/features/cli/dsl.md` -> the two rows the rule uses
- `truth-delta.md` -> the `MODIFY` of this feature

**Boundary**:

- Nothing beyond 4A: a wake prompt goes the way of every prompt. `src/wake.rs` gets a corrected comment only.

**Test Scope**:

- `specs/truth/features/cli/jobs/reporting-a-job.feature`

- [X] T013 [BDD-GREEN] Make the Test Scope all green
- [X] T014 [BDD-REFACTOR] Tidy what this feature touched, with the Test Scope still green

## Phase 4C: Every other feature, with the new stand-in

**Goal**: The six features this round does not change hold with a `tellme` that takes its prompt on standard input.

**Test Scope**:

- `specs/truth/features/cli/` — all 8 features

- [X] T015 [REGRESSION] The whole Test Scope is green

## Phase 4W: Witness Pins - what cannot be seen from outside

**Goal**: Each claim below has a test that turns red when its mechanism is broken.

**Shared Must Read**: `spec.md` -> FR-001, EC-002, EC-003, EC-004; `research.md` -> Decisions 1, 4

**Boundary**: unit tests beside the code; no change of behaviour.

- [X] T016 [WITNESS] A turn gets its prompt on standard input, and nothing of it as an argument
  - Dependencies: T011
  - Test Scope: unit tests of `src/process.rs`
  - Falsifier: give the prompt as an argument again
- [X] T017 [WITNESS] A long prompt does not hold up the start of its turn
  - Dependencies: T011
  - Read: `spec.md` -> EC-004; `research.md` -> Decision 4
  - Test Scope: unit tests of `src/process.rs`
  - Falsifier: write the prompt in the caller, without a thread
- [X] T018 [WITNESS] A turn that ends without reading its prompt is a turn that ended
  - Dependencies: T011
  - Read: `spec.md` -> EC-003
  - Test Scope: unit tests of `src/process.rs`
  - Falsifier: a write that ends trellis, or a turn whose end is not reported
- [X] T019 [WITNESS] A prompt is measured in bytes, not in characters
  - Dependencies: T011
  - Read: `spec.md` -> EC-002
  - Test Scope: unit tests of `src/input.rs`
  - Falsifier: count the characters
- [X] T020 [WITNESS] Each new scenario fails when its rule is broken
  - Dependencies: T011, T013
  - Test Scope: the five new scenarios
  - Falsifier: no limit; the limit one too low; the text taken from the input line before it is refused; the prompt among the arguments, with a stand-in that would take it

## Phase 4R: What the review of the pull request found

**Goal**: The findings of the review of pull request #10, run on Linux, are answered on this branch.

**Shared Must Read**: the review in the comments of pull request #10; `.cargo/config.toml`

**Boundary**: the unit tests of `src/process.rs` and their scripts, an accepted ADR's note, `STATUS.md`; no line of the program.

- [X] T026 The unit tests of `src/process.rs` start scripts that are files of the repository
  - Found by the review: a unit test that writes a `tellme` script and starts it at once failed there in 4 of 133 runs with `Text file busy`, when another test forked in between
  - The scripts are `tests/support/turns/{records,sleeps,ends,writes-without-end}/tellme`. The older test of a turn that writes without end wrote its script the same way and is changed with the three new ones
  - Through `make check` the unit tests run one at a time (`.cargo/config.toml`, since round 001, for this reason), and the failure was not expected there; it shows when the test program is run by itself, where that setting does not reach. On the Mac: through cargo 2.2 s, by itself 0.7 s
  - On the Mac the failure cannot be brought about: macOS does not refuse a script that is open for writing. Seen there: 30 of 30 unit tests pass through cargo, and the test program by itself, in parallel, 40 times
  - Not changed: `a_job_number_is_not_used_again_after_a_new_start` in `src/state.rs`, which the review saw fail in the same kind of run on `main` too. It is not of this round
- [X] T027 ADR 0001 says at D3 that this round replaces how a turn is started
- [X] T028 `STATUS.md`: the source of the row *Code gate on the Mac* names the runs of this round

## Phase 5: Delivery

- [X] T021 The README says how long a prompt may be
  - Read: `README.md` -> *Using it*
- [X] T022 `make check` is green on the Mac
  - Read: `spec.md` -> NFR-001
  - 5 of 5 runs green, 2026-12-24: 30 unit tests, 77 scenarios, 262 steps. The features take about 19 s where they took about 13 s: the three scenarios with a long paste.
  - Before the program was changed, with the new stand-in and steps: 67 of 77 scenarios red, as intended — every scenario in which a turn runs.
- [X] T023 `make check` is green on Linux on the same commit
  - Read: `spec.md` -> NFR-001; `STATUS.md` -> T6
  - Not done by the session that did the round: it was done on the Mac. Done by the reviewing session on the Linux workstation, at `07c8643`, and written down in its review of pull request #10: `make check` green — 30 unit tests, 77 scenarios, 262 steps — and the features 3 more times; the scan for private names over the 979 added lines, 0 matches over 13 patterns.
  - **The fault this round repairs was seen there, and seen gone**: on `main` a paste of 300,000 bytes gave `Argument list too long`; on this branch it arrived whole. `tellme` on Linux took 1,048,576 bytes, nearly all of them in characters of three bytes, whole; 1,048,577 were refused.
  - T026 came after that run and changes the unit tests. The gate has to be run again on Linux at the last commit before the merge; that is not done yet.
- [X] T025 The built program with the real `tellme`, and a local stand-in for the provider
  - Read: `spec.md` -> FR-008
  - Written down in `research.md`: a short prompt and one of 300,000 bytes arrived whole; one of 1,048,577 bytes was refused and not sent
- [X] T024 The round's pull request is open — pull request #10

## Pre-Delivery Inventory & Coverage Cross-Reference

### 1. Pre-Delivery Orphan Coverage Sweep

- `truth-delta.md`: 2 `MODIFY` rows of the tech stack → T001, T011, T016; 2 `MODIFY` rows of features → T011 to T014; 7 `ADD` DSL rows → T004 to T010; 1 moved DSL row → T003; 3 `NOOP` rows → none.
- `research.md`: Decision 1 → T011, T016; 2 → T011, T019, T020; 3 → T001 (the stand-in is never started without a prompt; unchanged in trellis); 4 → T017, T018; 5 → none (nothing changes on purpose); 6 → T001, T015; 7 → T002, T005 to T010.
- `ui/ui-plan.md`: the notice → T011.
- Orphaned artifacts: 0.

### 2. Claim→Witness Ledger

| Claim ID | Source Spec / Truth Anchor | Claimed Effect (Atomic Effect Claim) | Witness Type | Bound Task / Decision Record | Discriminating Falsifier | Status |
|---|---|---|---|---|---|---|
| CLM-001 | FR-001, SC-003; techstack *Agent program* | the prompt goes to standard input, nothing of it into the arguments | `[BDD-GREEN]`: every scenario, by the stand-in that refuses another call; `[WITNESS]` | T011, T015, T016 | the prompt as an argument | proven |
| CLM-002 | FR-002, SC-001 | 300,000 characters arrive whole | `[BDD-GREEN]`: *a pasted log of 300,000 characters* | T011 | the prompt as an argument, on Linux; a cut text anywhere | proven — on Linux the failure was seen on `main` and seen gone on this branch, by the reviewing session |
| CLM-003 | FR-003 | a wake prompt goes the same way | `[BDD-GREEN]`: every scenario with a report | T013, T015 | another way for reports | proven |
| CLM-004 | FR-004, EC-005, SC-002 | a prompt of 1,048,577 bytes starts no turn | `[BDD-GREEN]`: *one character too many* | T011, T020 | no limit | proven |
| CLM-005 | FR-005 | the notice gives the size and the limit | `[BDD-GREEN]`: *one character too many* | T011, T020 | no notice | proven |
| CLM-006 | FR-006, SC-002 | the whole text stays on the input line | `[BDD-GREEN]`: *one character too many*, *shortened by one character…* | T011, T020 | the text taken before it is refused | proven |
| CLM-007 | EC-001, SC-001 | exactly 1,048,576 bytes are sent, whole | `[BDD-GREEN]`: *shortened by one character…* | T011, T020 | the limit one too low | proven |
| CLM-008 | FR-007 | a prompt is not in the command line of its turn | `[BDD-GREEN]`: *the operator's prompt*, *the report of a job* | T011, T013, T020 | the prompt among the arguments, with a stand-in that would take it | proven |
| CLM-009 | EC-002 | the limit counts bytes | `[WITNESS]`: unit test of `src/input.rs` | T019 | count the characters | proven |
| CLM-010 | EC-003 | a turn that ends without reading is a turn that ended | `[WITNESS]`: unit test of `src/process.rs` | T018 | a write that ends trellis | proven |
| CLM-011 | EC-004 | a long prompt does not hold up the start of its turn | `[WITNESS]`: unit test of `src/process.rs` | T017 | write the prompt in the caller | proven |
| CLM-012 | FR-008 | trellis works with `tellme` as it is | the measurement in `research.md`, and a stand-in that takes the prompt the same way | T001, T025 | a `tellme` that does not read standard input | proven — also with the built program and the real `tellme` (T025) |
| CLM-013 | NFR-001 | the gate passes on macOS and on Linux | the gate on both | T022, T023 | a red run | proven on macOS; on Linux proven at `07c8643` by the reviewing session, to be run again at the last commit (T023) |
