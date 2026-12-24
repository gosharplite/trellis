# Functional Spec: A job's log that cannot be written

**Plan Package**: `specs/plans/007-a-log-that-cannot-be-written`

**Created Date**: 2026-12-25

**Status**: Draft

**Input**: User description: "Use AIxBDD process to close https://github.com/gosharplite/trellis/issues/13. Don't stop if possible." Issue #13 holds findings F6, F7 and F8 of `MESSAGES.md`, which the review of round 006 left. It is task T10 in `STATUS.md`.

Names follow the [domain model](../../../docs/domain-model/trellis.modelith.md): a **Job** is a command an **Agent** put in the background with `trellis bg`; its **Report** tells the Agent how it ended and where its output is. As in round 006, the file with a Job's output is called its **log**, and the small file beside it that says that output is missing is called its **mark**.

This round repairs behaviour of round 006 (MODIFY). FR-007 there says that a Report must say so when not all of a Job's output could be written to its log. Three things are not right about it: a Report can say so when it is not true, it can keep quiet when it is true, and it can come much too late.

## User Scenarios & Testing *(required)*

### User Story 1 - A report says that output is missing only when it is (Priority: P1)

As the operator, I want a Job's Report to say that output is missing only when that is so, so that the Agent does not run a good Job again or distrust a good result.

**Why this priority**: It is the one weakness of the three that shows in ordinary use, with no full disk: a misspelled program is enough. Seen on the Linux workstation: 7 marks were left by 1,200 starts that failed, and the next Job, which printed one line and lost nothing, was reported with `output incomplete`.

**Independent verification method**: Leave the mark of a start that failed in the StateFolder, start a Job that prints one line and ends, and read the Report the Agent gets: the line is there, and nothing says that output is missing.

**Acceptance scenarios**:

1. **Given** a start of a Job has failed and left its mark, **When** the next Job prints a line and ends, **Then** its Report holds the line and does not say that output is missing.

**Functional Requirements (FR)**:

- **FR-001**: A Job's Report MUST NOT say that output is missing when all of the Job's output is in its log, whatever an earlier start has left behind. [Verification Intent: observable → acceptance scenario 1]
- **FR-002**: A start of a Job that fails MUST NOT leave a mark, however late the copying of that start's output begins. [Verification Intent: unobservable through the scenarios — which of two processes comes first cannot be arranged from outside → unit pin: copying that finds its log gone leaves no mark; and a count over many failed starts, by hand]

---

### User Story 2 - A report never keeps quiet about missing output (Priority: P2)

As the operator, I want a Report to say that output is missing whenever not all of it could be written, also when nothing can be noted in the StateFolder, so that the Agent never takes a cut log for a whole one.

**Why this priority**: It is a loss without a sign, which round 006 is against. It needs a disk that is really full, or the death of the process that copies the output, so it is rarer than story 1. The second was found while this round was measured: a Job with little output was then reported as if nothing were missing, and one that printed more than a pipe holds stood still for ever.

**Independent verification method**: Let a Job print more than its log can take, in a StateFolder where no new file can be made. Read the Report: it says that output is missing, and why.

**Acceptance scenarios**:

1. **Given** a Job is running and its log cannot grow beyond a size, **When** the Job prints more than that and ends, **Then** its Report says that output is missing, and why.
2. **Given** the same, and no new file can be made beside the log, **When** the Job prints more than that and ends, **Then** its Report says the same.
3. **Given** a Job is running, **When** the copying of its output is killed, and the Job then prints more than a pipe holds and ends, **Then** the Job has not been held up, and its Report says that output is missing.
4. **Given** the same as in 2, and the Job has printed more than its log can take and goes on, **When** trellis ends and is started again, **Then** the Report of the Job that was cut off says that output is missing.

**Functional Requirements (FR)**:

- **FR-003**: When not all of a Job's output could be written to its log, the Job's Report MUST say so, also when no mark could be made. [Verification Intent: observable → acceptance scenarios 1 and 2]
- **FR-004**: The Report MUST name the reason when one is known, and MUST leave it out, without an empty pair of brackets, when none is. [Verification Intent: a known reason: observable → acceptance scenario 1; an unknown one: unobservable at a reasonable cost → unit pin]
- **FR-005**: When the copying of a Job's output ends before that output does, the Job MUST NOT be held up or ended by that, and its Report MUST say that output is missing. [Verification Intent: observable → acceptance scenario 3]
- **FR-006**: What trellis was told about missing output MUST outlive it: a Report that is made after the next start MUST still say that output is missing. [Verification Intent: observable → acceptance scenario 4]

---

### User Story 3 - The end of a job is told whatever became of its output (Priority: P3)

As the operator, I want the Report of a Job to come soon after its end, also when its last output cannot be written and the Job has left a process behind, so that a full disk does not make the Agent wait for as long as that process lives.

**Why this priority**: Without it the Report comes only when the process ends that the Job left behind; for a server that may be never. It needs a log that cannot be written *and* output that is still on its way when the Job ends, so it is the rarest of the three.

**Independent verification method**: With a log that cannot take all of it, let a Job print its output while the copying stands still, leave a process behind that keeps the output open, and end; then let the copying go on. The Report comes within 5 seconds, while the process is still running.

**Acceptance scenarios**:

1. **Given** a Job is running and its log cannot grow beyond a size, **When** the copying of its output stands still while the Job prints more than that, leaves a process behind and ends, and then goes on, **Then** the Report comes within 5 seconds, while that process is still running, and says that output is missing.

**Functional Requirements (FR)**:

- **FR-007**: The end of a Job MUST be told as soon as it is known that not all of its output can be written, also while a process the Job left behind keeps its output open. [Verification Intent: observable → acceptance scenario 1]
- **FR-008**: When nothing can be learned about a Job's last output, trellis MUST NOT wait for it longer than 10 seconds after the end of the Job: it MUST tell the end then, and the Report MUST say that output is missing. [Verification Intent: unobservable at a reasonable cost → unit pin: neither the log, nor the copying, nor its end gives an answer]

### Edge Cases

- **EC-001**: When somebody empties or removes the log of a running Job, the end of the Job MUST still be told, after the waiting of FR-008 at the latest. [Verification Intent: unobservable at a reasonable cost → the unit pin of FR-008: the log never reaches its size]
- **EC-002**: When a Job has ended and left a process behind that goes on writing, and everything can be written, the Report MUST come as before and MUST NOT say that output is missing. [Verification Intent: observable → the scenario of round 001 with a process left behind by a job, unchanged; and a unit pin: the log has its size, the copying goes on]
- **EC-003**: When another version of trellis is installed over the one that is running, a Job that is started afterwards MUST still have its output in its log. [Verification Intent: the start: observable → the scenario *a new version is installed while the conversation is open* of round 006, unchanged; between two different versions: unobservable for one program → by hand on the Mac, where the running trellis then starts the new program]
- **EC-004**: When whatever trellis has started is asked to end together with it, as at a logout, what a Job still writes MUST reach its log. [Verification Intent: observable → the scenario *everything is asked to end*]
- **EC-005**: When a Job writes its last output while trellis is ending it and that output cannot be written, the Report after the next start MUST say that output is missing, also when no mark could be made. [Verification Intent: observable → the scenario *the last words of a job that was cut off*]
- **EC-006**: When the last output of a Job is slow to reach its log and no other process can add to it, the Report MUST wait for it, within the limit of FR-008. [Verification Intent: observable → the scenario *the copying is slow*]
- **EC-007**: Words that something other than the copying itself writes among its messages, such as a warning of the system at the start of every program, MUST NOT make a Report say that output is missing. [Verification Intent: unobservable at a reasonable cost → unit pin]

## Requirements *(required)*

> Each user story's dedicated FR / NFR are listed directly under the story; this section keeps only what spans several stories.

### Global Requirements

#### Functional Requirements

- **FR-009**: A Job whose output can all be written MUST be started, refused and reported as before. [Verification Intent: observable → the scenarios of the earlier rounds, unchanged]

#### Non-Functional Requirements

- **NFR-001**: The gate MUST pass on macOS and on Linux on the same commit. [Verification Intent: observable → the gate on both systems]

### Key Entities

- **Log**: the file with a Job's output, `jobs/<number>.log` in the StateFolder.
- **Mark**: the file `jobs/<number>.log.incomplete` beside it, which says that output is missing, and why. It is what a trellis finds that was not there when the output was lost.
- **Job**: what trellis keeps of it now also says that output is missing, and why.
- **Report**: what the Agent is told about a Job.

## Success Criteria *(required)*

### Measurable Outcomes

- **SC-001**: 1,200 starts that fail leave 0 marks; before this round they left 7. [Verification Intent: unobservable through the scenarios → a count by hand on Linux, before and after; the reason is pinned as FR-002 says]
- **SC-002**: With a log that cannot take all of a Job's output, 100% of the Reports say so: with a mark, without one, when the copying was killed, and after the next start of trellis. [Verification Intent: observable → User Story 2 acceptance scenarios 1 to 4]
- **SC-003**: The Report of User Story 3 comes in less than 5 seconds; before this round it came after 12.0 and 25.2 seconds, the lifetimes of the processes left behind. [Verification Intent: observable → User Story 3 acceptance scenario 1]
- **SC-004**: With each repair of this round taken away, a check of this round fails. [Verification Intent: observable → runs, each with one repair undone]

## Assumptions

- The 10 seconds of FR-008 are a choice of this round, not of the operator. What is still on its way when a Job ends is at most what a pipe holds, 64 KiB as a rule, and a disk that works takes that in milliseconds.
- When trellis has ended or was killed before it was told that output is missing, the next trellis knows it from the mark. When no mark could be made either, or when the kept state cannot be written, nobody knows it. An ending trellis waits half a second to be told.
- When a log stops being writable only after the Report was made, because a process the Job left behind goes on writing, nobody is told. That stays as round 006 left it.
- Nothing changes on the ConversationScreen: the line that tells the operator the end of a Job does not speak of its output, as before.
- A limit on the size of files stands in for a full disk in the checks: a write fails in the same place, with another reason.
