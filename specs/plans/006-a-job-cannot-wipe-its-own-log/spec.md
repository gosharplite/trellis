# Functional Spec: A job cannot wipe its own log

**Plan Package**: `specs/plans/006-a-job-cannot-wipe-its-own-log`

**Created Date**: 2026-12-24

**Status**: Draft

**Input**: User description: "請用 AIxBDD 流程關閉 issue #9 的第三項". Issue #9 is *Three weaknesses to repair*; its third item is *A job can wipe its own log*. It is task T8 in `STATUS.md`.

Names follow the [domain model](../../../docs/domain-model/trellis.modelith.md): a **Job** is a command an **Agent** put in the background with `trellis bg`; its **Report** tells the Agent how it ended and where its output is. The file with a Job's output is called its **log** here.

This round repairs behaviour of round 001 (MODIFY): FR-009 there says that all of a Job's output is kept in a file. A Job could empty that file itself. One thing must stay as it is and is stated here because the repair touches it: what happens to a Job when trellis is killed.

## User Scenarios & Testing *(required)*

### User Story 1 - All of a job's output is kept, whatever the job does with it (Priority: P1)

As the operator, I want everything a Job writes to be in its log and in its Report, so that the Agent never acts on a Report that is missing most of the output without any sign of it.

**Why this priority**: A Job whose command writes with `> /dev/stderr`, a common line in scripts, emptied its own log on Linux: of four lines the Report held two, and 18 bytes of nothing between them. The Agent reads the Report and takes it for whole.

**Independent verification method**: Let a Job print two lines, then write a line to its standard error by its name, then print a last line. Read the Report the Agent gets and the log: four lines, in the order they were written.

**Acceptance scenarios**:

1. **Given** a Job is running, **When** it prints lines, writes one to its standard error by its name, prints another and ends, **Then** its Report and its log hold all of the lines, in their order.
2. **Given** a Job is running, **When** it writes to its standard output by its name, or lets another program write to its standard error by its name, **Then** the same holds.
3. **Given** a Job is running, **When** it cuts its standard output to nothing and goes on writing, **Then** its Report and its log still hold everything it wrote before and after.

**Functional Requirements (FR)**:

- **FR-001**: The system MUST keep everything a Job writes to its standard output and its standard error in the Job's log, in the order it was written, whatever the Job does with those two: opening them again by name, or cutting them. [Verification Intent: observable → acceptance scenarios 1, 2 and 3]
- **FR-002**: A Job's Report MUST be made from all the output the Job had written when it ended. [Verification Intent: observable → acceptance scenarios 1 and 3: the Report holds exactly the lines of the log]
- **FR-007**: When not all of a Job's output could be written to its log, the Job MUST NOT be held up or ended by that, and its Report MUST say that the output is incomplete, before the output it repeats. [Verification Intent: unobservable through the scenarios at a reasonable cost — it needs a log that cannot be written → unit pins: a file that cannot be written does not stop the reading and is marked; a report says when not all of the output is in its file]

---

### User Story 2 - A job outlives a trellis that is killed, with its output (Priority: P2)

As the operator, I want a Job to go on when trellis itself is killed, and its later output to reach its log, so that a crash of trellis does not also cut off the work it had started, and the next start can tell the Agent where the output is.

**Why this priority**: It is what trellis does today and what ADR 0001 says: a trellis that is killed ends nothing. The repair of story 1 could have changed it — with the output copied by trellis itself, a Job is ended by the system at its next write after trellis is gone. The operator was asked and chose to keep it.

**Independent verification method**: Start a Job, kill trellis with signal 9, then let the Job print a line, wait a second, print another and end. Read the log: both lines. Look for what copied them: nothing is left.

**Acceptance scenarios**:

1. **Given** a Job is running, **When** trellis is killed and the Job goes on writing for a second and ends, **Then** the log holds everything it wrote after the kill.
2. **Given** that Job has ended, **When** somebody looks for what copied its output, **Then** nothing is left of it.

**Functional Requirements (FR)**:

- **FR-003**: When trellis is killed, a running Job MUST NOT be ended by that, also when it writes afterwards, and what it writes afterwards MUST reach its log. [Verification Intent: observable → acceptance scenario 1]
- **FR-004**: Whatever copies a Job's output MUST end by itself when nothing can write that output any more. [Verification Intent: observable → acceptance scenario 2]

---

### User Story 3 - What a job says while it is ended is kept (Priority: P3)

As the operator, I want what a Job writes while trellis ends it to be in its log, so that a Job that says why it stopped, or how far it came, is not cut off in the middle of saying it.

**Why this priority**: It held before, because the Job wrote the file itself. It is named so that the repair does not lose it.

**Independent verification method**: Start a Job that prints a line when it is asked to end. Close the terminal. Read the log: the line is there.

**Acceptance scenarios**:

1. **Given** a Job that prints a line when it is asked to end, **When** the terminal closes, **Then** the log holds that line, and nothing that trellis started is still running.

**Functional Requirements (FR)**:

- **FR-005**: What a Job writes between being asked to end and its end MUST reach its log. [Verification Intent: observable → acceptance scenario 1]

### Edge Cases

- **EC-001**: When a Job writes much, fast — 1,000 lines at once — its log MUST hold all of it, and the Report MUST say so. [Verification Intent: observable → the scenario *a thousand lines* of round 001, unchanged]
- **EC-002**: When a Job has ended and left behind a process that keeps the Job's output open, the Job's end MUST still be told, and its Report delivered. [Verification Intent: observable → the scenarios of round 001 with a process left behind by a job, unchanged]
- **EC-003**: When a command given to `trellis bg` cannot be started, the system MUST make no Job, as before. [Verification Intent: observable → the scenario *a misspelled program* of round 001, unchanged]

## Requirements *(required)*

> Each user story's dedicated FR / NFR are listed directly under the story; this section keeps only what spans several stories.

### Global Requirements

#### Functional Requirements

- **FR-006**: `trellis bg` MUST still return in under 1 second. [Verification Intent: observable → the scenario *a job that runs long* of round 001, unchanged]
- **FR-008**: A Job MUST be startable also after the file of the program was replaced by a new one while trellis runs, as it was before this round. [Verification Intent: observable → the scenario *a new version is installed while the conversation is open*; on Linux only can it fail]

#### Non-Functional Requirements

- **NFR-001**: The gate MUST pass on macOS and on Linux on the same commit. [Verification Intent: observable → the gate on both systems]

### Key Entities

- **Log**: the file with a Job's output, `jobs/<number>.log` in the StateFolder.
- **Report**: what the Agent is told about a Job; it repeats the output when that is short.

## Success Criteria *(required)*

### Measurable Outcomes

- **SC-001**: For each of four ways in which a Job could empty or cut its log, 100% of what it wrote is in the log and in the Report. [Verification Intent: observable → User Story 1 acceptance scenarios 1, 2 and 3]
- **SC-002**: After trellis is killed, 100% of what a Job writes in the next second is in its log; with the output copied by trellis itself, 0%. [Verification Intent: observable → User Story 2 acceptance scenario 1]
- **SC-003**: With each repair of this round taken away, a check of this round fails. [Verification Intent: observable → runs, each with one repair undone]

## Assumptions

- A Job's standard output and standard error are no longer the file itself. A program that asks what its output is gets another answer than before; it was not a terminal before and is none now.
- One more process runs for every Job, for as long as anything can write the Job's output. It is not among what "ends with trellis": it ends by itself.
- A process that a Job left behind and that keeps the output open keeps that copying process alive too, as it kept the file open before.
- When the log cannot be written — a full disk — what could not be written is lost, as it was before. What is no longer as before: the Job itself does not get the error, so its exit code does not show it. The Report says it instead (FR-007). When the log stops being writable only after the Report was made — a process the Job left behind goes on writing — nobody is told.
- This is the last of the three items of issue #9.
