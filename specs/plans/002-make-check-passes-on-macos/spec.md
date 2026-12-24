# Functional Spec: `make check` passes on macOS

**Plan Package**: `specs/plans/002-make-check-passes-on-macos`

**Created Date**: 2026-12-24

**Status**: Draft

**Input**: User description: "請用 AIxBDD 流程關閉 https://github.com/gosharplite/trellis/issues/4 — Don't stop if possible. Provide PR link for review." Issue #4 is *Round 002 (part of T3): make check fails on macOS in four scenarios*; it is task T4 in `STATUS.md`.

Names follow the [domain model](../../../docs/domain-model/trellis.modelith.md): a **Turn** is one whole run of `tellme`; a **Job** is a command put in the background with `trellis bg`. Two more words are used here. **The gate** is `make check`: format, lints, unit tests, and every scenario of `specs/truth/features/` against the built program. **A check** is one scenario of the gate, with the steps and stand-ins that run it.

This round changes no behaviour of trellis. Every requirement of round 001 stays as it is. What changes is that the gate tells the truth about trellis on macOS as it does on Linux: this is new (ADD), and it changes how four existing checks are carried out (MODIFY), not what they claim.

## User Scenarios & Testing *(required)*

### User Story 1 - A green gate on macOS (Priority: P1)

As the operator, I want the gate to pass on the Mac when trellis is right, so that a red gate there means a fault of trellis and nothing else, and a session on the Mac can deliver a round.

**Why this priority**: Today four checks fail on macOS although trellis does what they ask. A gate that is red for reasons of its own hides every real fault behind it, and no round can be delivered from the Mac.

**Independent verification method**: On macOS, with the tools the README names, run `make check` on the round's branch and read the result: every scenario passed, exit code 0. Run it on Linux on the same commit and read the same.

**Acceptance scenarios**:

1. **Given** the repository on macOS, **When** the gate is run, **Then** every scenario of `specs/truth/features/` passes and the gate ends with exit code 0.
2. **Given** the same commit on Linux, **When** the gate is run, **Then** every scenario passes there too.
3. **Given** a Turn leaves a process behind in a session of its own, **When** the check for it runs on macOS, **Then** such a process really exists while the check reads that the Turn has ended.
4. **Given** a Job prints 1000 lines, **When** the check for it runs on macOS, **Then** the Job's output file holds those 1000 lines and nothing that the check's own tools wrote.
5. **Given** a Job is started in a folder that is reached through a symbolic link, **When** the check for it runs, **Then** it finds that the Job ran in that folder.
6. **Given** trellis is killed while a Turn is open, **When** the check reads the record of Turns afterwards, **Then** the record holds the start and the end of each Turn and nothing else.

**Functional Requirements (FR)**:

- **FR-001**: Every scenario of `specs/truth/features/` MUST pass on macOS and on Linux, on the same commit. [Verification Intent: observable → acceptance scenarios 1 and 2]
- **FR-002**: A check MUST NOT need a program that one of the two systems does not have, and MUST run with the shell each system brings. [Verification Intent: observable → acceptance scenarios 1, 3, 4 and 6]
- **FR-003**: A check that compares a place in the file system MUST hold when that place is reached through a symbolic link. [Verification Intent: observable → acceptance scenario 5]
- **FR-004**: What a check's own tools write MUST NOT appear in what the check reads as the work of trellis, a Turn or a Job. [Verification Intent: observable → acceptance scenarios 4 and 6]

---

### User Story 2 - A check that cannot measure fails (Priority: P2)

As the operator, I want a check that judges a measured value to fail when nothing was measured, so that a green gate on a system never rests on a number that was not there.

**Why this priority**: Found while the four failures were examined: on macOS the time `trellis bg` takes was read as 0, so the check "in under 1 second" passed without measuring anything. It is second because it hides a fault instead of showing a false one.

**Independent verification method**: Take the measurement away from the check for the time of `trellis bg` and run it: it fails and says that the time was not measured.

**Acceptance scenarios**:

1. **Given** the agent puts a long command in the background, **When** the check for the time runs on macOS, **Then** the time `trellis bg` took is measured and is under 1 second.
2. **Given** the time cannot be measured, **When** the check runs, **Then** it fails and says so.

**Functional Requirements (FR)**:

- **FR-005**: The check of the time `trellis bg` takes (round 001, NFR-001) MUST measure that time on macOS and on Linux. [Verification Intent: observable → acceptance scenario 1]
- **FR-006**: A check that judges a measured value MUST fail when the value was not measured. [Verification Intent: observable → acceptance scenario 2]

---

### User Story 3 - The README says what is tested (Priority: P3)

As somebody who wants to use trellis on a Mac, I want the README to say on which systems trellis is tested, so that I know what I can rely on.

**Why this priority**: It follows from story 1 and is true only when story 1 holds.

**Independent verification method**: Read the line of the README that names the systems, and compare it with the gate's result on each of them.

**Acceptance scenarios**:

1. **Given** the gate passes on macOS and on Linux, **When** somebody reads the README, **Then** it names both systems as tested, and no longer says "tested on Linux only".

**Functional Requirements (FR)**:

- **FR-007**: The README MUST name the systems on which the gate passes, and only those. [Verification Intent: observable → acceptance scenario 1, by the gate's result on each system named]

### Edge Cases

- **EC-001**: When the system has no command that starts a process in a session of its own, the check of a process left behind by a Turn MUST still start one. [Verification Intent: observable → User Story 1 acceptance scenario 3]
- **EC-002**: When the system's shell writes a line for each helper process it ends, that line MUST NOT reach the Job's output file. [Verification Intent: observable → User Story 1 acceptance scenario 4]
- **EC-003**: When the temporary folder of the system is a symbolic link, the check of a Job's folder MUST compare like with like. [Verification Intent: observable → User Story 1 acceptance scenario 5]
- **EC-004**: When the stand-in for `tellme` cannot write its reply because trellis is gone, the reply MUST NOT end up in the record of Turns. [Verification Intent: observable → User Story 1 acceptance scenario 6]
- **EC-005**: When the system's shell does not know the time in microseconds, the time MUST come from somewhere else, not be taken as 0. [Verification Intent: observable → User Story 2 acceptance scenario 1]

## Requirements *(required)*

> Each user story's dedicated FR / NFR are listed directly under the story; this section keeps only what spans several stories.

### Global Requirements

#### Functional Requirements

- **FR-008**: The round MUST NOT change what any scenario of `specs/truth/features/` claims: no `Rule`, `Example` or step sentence is added, changed or removed. [Verification Intent: observable → the feature files are the same before and after; `git diff --stat` over `specs/truth/features/**/*.feature` reads 0 files]

#### Non-Functional Requirements

- **NFR-001**: The gate on macOS MUST need no tool beyond those the README and the bootstrap name. [Verification Intent: observable → User Story 1 acceptance scenario 1, run on a Mac that has only those]

### Key Entities

- **The gate**: `make check`; green or red for one commit on one system.
- **Check**: one scenario with the steps and stand-ins that run it.
- **Stand-in**: a script that plays `tellme`, or a Job, in a check.
- **Record of Turns**: what the stand-in for `tellme` writes down, the start and the end of each Turn.

## Success Criteria *(required)*

### Measurable Outcomes

- **SC-001**: On macOS, 72 of 72 scenarios pass and the gate ends with exit code 0. [Verification Intent: observable → User Story 1 acceptance scenario 1]
- **SC-002**: On Linux, on the same commit, 72 of 72 scenarios pass. [Verification Intent: observable → User Story 1 acceptance scenario 2]
- **SC-003**: For each of the five repairs of this round, the check it repairs fails on macOS when the repair is taken away. [Verification Intent: observable → five runs, each with one repair undone]
- **SC-004**: In 3 runs of the features in a row on macOS, 0 scenarios fail. [Verification Intent: observable → three runs]

## Assumptions

- "macOS" is the Mac of this repository's records: Apple silicon, the shell the system brings (`bash` 3.2), the Command Line Tools. Other versions of macOS are not measured.
- "Linux" is the Linux workstation of the records. This round is done on the Mac; the gate on the Linux workstation is run on the round's branch before its pull request is merged, as `STATUS.md` says for T4.
- No file under `src/` changes. Should a cause turn out to be a fault of trellis, the round goes back to this step first.
- The other items of T3 stay in T3.
- A machine that runs the gate on both systems by itself is not part of this round.
