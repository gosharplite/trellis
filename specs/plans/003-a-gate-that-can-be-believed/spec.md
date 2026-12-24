# Functional Spec: A gate that can be believed

**Plan Package**: `specs/plans/003-a-gate-that-can-be-believed`

**Created Date**: 2026-12-24

**Status**: Draft

**Input**: User description: "請用 AIxBDD 流程關閉 issue #6，一併修 F3". Issue #6 is *A unit test fails in bursts on macOS and turns the gate red (finding F2)*; F3 is the finding in `MESSAGES.md` about a scenario that failed once. Both are task T5 in `STATUS.md`.

Names follow the [domain model](../../../docs/domain-model/trellis.modelith.md): a **Turn** is one whole run of `tellme`. As in round 002, **the gate** is `make check`, and **a check** is one unit test or one scenario of it, with what runs it.

This round is meant to change no behaviour of trellis. It changes how two checks wait (MODIFY of how they are carried out, not of what they claim). Should the examination show that trellis itself is at fault, that fault becomes a requirement of this spec before anything is repaired.

## User Scenarios & Testing *(required)*

### User Story 1 - A red gate means a fault (Priority: P1)

As the operator, I want the gate to be red only when something is wrong with trellis, so that I can believe a red gate without running it again, and a session can close out and deliver on the Mac.

**Why this priority**: On the Mac the gate was red in 7 of 13 runs on one day because of one unit test, and once more because of one scenario, while trellis did what both ask. A gate that is red half the time is run again until it is green, and then a real fault is run away too.

**Independent verification method**: On the Mac, run `make check` 20 times one after another on the round's branch and count the red runs: 0. Run it on Linux on the same commit.

**Acceptance scenarios**:

1. **Given** the repository on the Mac, **When** the gate is run 20 times one after another, **Then** it is green every time.
2. **Given** the same commit on Linux, **When** the gate is run, **Then** it is green.
3. **Given** a Turn that is slow to write its first line, **When** the check of a Turn that writes without end runs, **Then** it waits for that first line and passes.
4. **Given** a scenario that writes down the number of a process it starts, **When** the scenario goes on, **Then** the number is written down before anything depends on it.

**Functional Requirements (FR)**:

- **FR-001**: A check MUST NOT fail because a process it started took longer to begin than a fraction of a second, as long as it begins within the patience the checks give everywhere else. [Verification Intent: observable → acceptance scenario 3]
- **FR-002**: A check that counts or reads what a scenario wrote down MUST find it written: the step that causes the writing waits for it. [Verification Intent: observable → acceptance scenario 4]
- **FR-003**: The gate MUST be green on the Mac in 20 runs one after another, and green on Linux on the same commit. [Verification Intent: observable → acceptance scenarios 1 and 2]

---

### User Story 2 - A patient check is as sharp as before (Priority: P2)

As the operator, I want the repaired checks to fail as before when trellis breaks the rule they stand for, so that patience does not turn into looking away.

**Why this priority**: The quickest way to a green gate is a check that accepts anything. It is second only because it is judged on the repairs of story 1.

**Independent verification method**: Break the rule each check stands for, once, and run the check: it fails.

**Acceptance scenarios**:

1. **Given** trellis lets more lines of a Turn wait than its limit, **When** the check of a Turn that writes without end runs, **Then** it fails.
2. **Given** trellis lets a Turn go on writing while nothing is shown, **When** that check runs, **Then** it fails.
3. **Given** a process of a Turn that outlives the end of trellis, **When** the check that nothing is still running runs, **Then** it fails.

**Functional Requirements (FR)**:

- **FR-004**: The check of a Turn that writes without end MUST still ask for exactly as many waiting lines as the limit of trellis, and for exactly one more after one line was shown. [Verification Intent: observable → acceptance scenarios 1 and 2]
- **FR-005**: The check that nothing trellis started is still running MUST still count every process the scenario started, and fail when one outlives trellis. [Verification Intent: observable → acceptance scenario 3]

### Edge Cases

- **EC-001**: When a Turn never writes a line, the check of a Turn that writes without end MUST fail, and say that no line came, not that too few came. [Verification Intent: observable → User Story 1 acceptance scenario 3, with a Turn that writes nothing]
- **EC-002**: When the number of a started process is never written down, the step that waits for it MUST fail and name what it waited for. [Verification Intent: observable → User Story 1 acceptance scenario 4, with the writing taken away]

## Requirements *(required)*

> Each user story's dedicated FR / NFR are listed directly under the story; this section keeps only what spans several stories.

### Global Requirements

#### Functional Requirements

- **FR-006**: The round MUST NOT change what any scenario of `specs/truth/features/` claims: no `Rule`, `Example` or step sentence is added, changed or removed. [Verification Intent: observable → `git diff --stat` over `specs/truth/features/**/*.feature` reads 0 files]
- **FR-007**: The round MUST name, for each of the two failures, its cause and the run that shows it. [Verification Intent: observable → `research.md` holds, for each, the run with the failure brought about on purpose]
  - **Accepted as not fully met, by the operator, 2026-12-24** (recorded in a comment on pull request #7): *"Yes, accept closing issue #6"*. For the scenario the cause is named and shown. For the unit test the failure is brought about on purpose and repaired, but what made a turn slow to start on the Mac that evening is not found. The round is delivered with that open, because the repaired test tells a late line from an absent one. A later failure with `no line came from the turn` is a new finding, not issue #6.

#### Non-Functional Requirements

- **NFR-001**: The repairs MUST NOT make the gate slower by more than 2 seconds when everything is right. [Verification Intent: observable → the time of the unit tests and of the features before and after]

### Key Entities

- **The gate**: `make check`; green or red for one commit on one system.
- **Check**: one unit test or one scenario, with the steps and stand-ins that run it.
- **Patience**: how long a check waits for something to happen before it calls it a failure.

## Success Criteria *(required)*

### Measurable Outcomes

- **SC-001**: On the Mac, 20 of 20 runs of the gate one after another are green. [Verification Intent: observable → User Story 1 acceptance scenario 1]
- **SC-002**: On Linux, on the same commit, the gate is green. [Verification Intent: observable → User Story 1 acceptance scenario 2]
- **SC-003**: Each of the two failures is brought about on purpose once, fails without its repair and passes with it. [Verification Intent: observable → two pairs of runs]
- **SC-004**: With the rule each check stands for broken once, the check fails. [Verification Intent: observable → User Story 2, three runs]

## Assumptions

- "The Mac" and "Linux" are the two machines of this repository's records. This round is done on the Mac; the gate on the Linux workstation is run on the round's branch before its pull request is merged, as `STATUS.md` says for T5.
- A unit test is part of the product's code. Changing how it waits is done in this round; changing what trellis does is not, unless the examination demands it and this spec says so first.
- The other items of T3 stay in T3.
