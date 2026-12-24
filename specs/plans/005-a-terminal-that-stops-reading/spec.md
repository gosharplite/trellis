# Functional Spec: A terminal that stops reading

**Plan Package**: `specs/plans/005-a-terminal-that-stops-reading`

**Created Date**: 2026-12-24

**Status**: Draft

**Input**: User description: "請用 AIxBDD 流程關閉 issue #9 的第二項". Issue #9 is *Three weaknesses to repair*; its second item is *A terminal that stops reading loses the end of a reply and blocks trellis*. It is task T7 in `STATUS.md`.

Names follow the [domain model](../../../docs/domain-model/trellis.modelith.md): a **Turn** is one whole run of `tellme`; a **Job** is a command put in the background with `trellis bg`; the **ConversationScreen** is the terminal trellis owns. Here, **a terminal that does not read** is one that, for a while, takes nothing of what trellis writes to it: what is written waits in the terminal as far as there is room, and then the writer has to wait. **A terminal that reads slowly** takes less in a second than a Turn writes, all the time, as over a slow connection.

This round repairs behaviour of round 001 (MODIFY): FR-003 and FR-004 there say that every reply and its progress are shown, and NFR-001 that `trellis bg` returns in under 1 second. Both were broken by a terminal that does not read. Nothing is shown differently when the terminal reads.

## User Scenarios & Testing *(required)*

### User Story 1 - No line of a reply is lost (Priority: P1)

As the operator, I want every line of a reply on my screen, also when my terminal was busy with something else for a moment, so that I never read a reply that ends early without knowing it.

**Why this priority**: Today the end of a reply disappears without a notice when the terminal does not read for more than half a second while more lines wait than trellis lets wait. Measured before the round: of a reply of 600 lines, 261 were shown and 339 were gone, and the screen said `ready`. The operator acts on a reply that is not whole.

**Independent verification method**: Let the stand-in reply with 600 numbered lines, send a prompt, and let the terminal read nothing for 2 seconds. Then read the screen: lines 1 to 600, in order, and `ready` after them.

**Acceptance scenarios**:

1. **Given** a reply of 600 lines, **When** the terminal does not read for 2 seconds while it arrives, **Then** all 600 lines are on the screen afterwards, in their order, and the Turn has ended.
2. **Given** a Turn whose process has ended while lines of it still wait, **When** the terminal reads again, **Then** the Turn ends only after its last line was shown.
3. **Given** a Turn that has ended and left behind a process that goes on writing, **When** the terminal reads as usual, **Then** the Turn still ends, as before.
4. **Given** a reply of 600 lines, **When** the terminal reads slowly all the time, so that showing the reply takes longer than the limit for what a Turn left behind, **Then** all 600 lines are on the screen, in their order, and the Turn has ended after them.

**Functional Requirements (FR)**:

- **FR-001**: The system MUST show every line a Turn has written before it treats the Turn as ended, however long the terminal does not read and however slowly it reads. [Verification Intent: observable → acceptance scenarios 1 and 4]
- **FR-002**: The system MUST NOT take a Turn's output for finished while lines of it wait to be shown and none is being taken. [Verification Intent: unobservable in its timing through the screen → unit pin: a turn whose lines nobody takes for two seconds; also acceptance scenario 1]
- **FR-003**: A process that a Turn left behind and that goes on writing MUST NOT keep that Turn open beyond the limit trellis has for it, when its lines are being shown. [Verification Intent: unobservable at a reasonable cost through the screen → unit pin: a writer left behind, its lines taken slower than they come]
- **FR-009**: The limit for what a Turn left behind MUST begin only when everything the Turn itself had written by the end of its process has been shown. What was in the Turn's two pipes at that moment counts as the Turn's own, whoever wrote it. [Verification Intent: unobservable in its timing through the screen → unit pin: a turn whose lines are taken slowly; also acceptance scenario 4]

---

### User Story 2 - trellis goes on working while the terminal does not read (Priority: P2)

As the operator, I want trellis to go on with everything that does not need my screen while the terminal does not read, so that a busy terminal does not stop the agent's work or keep trellis from ending.

**Why this priority**: Today trellis does nothing at all while it waits for the terminal: `trellis bg` gets no answer, and a request to end is not heard. It is second because it loses no text, but it breaks NFR-001 of round 001 and can leave trellis hanging.

**Independent verification method**: Hold a Turn open, let it write more progress than the terminal keeps unread, and let the terminal read nothing. Then let the agent run `trellis bg`: it returns with a job number within 1 second. Then tell trellis to end: it ends within 5 seconds, and nothing it started is left.

**Acceptance scenarios**:

1. **Given** a Turn is running and the terminal does not read what it writes, **When** the agent runs `trellis bg` with a long command, **Then** it gets the Job's number within 1 second, and the Job runs.
2. **Given** a Turn is running and the terminal does not read what it writes, **When** trellis is told to end, **Then** it ends within 5 seconds, and nothing it started is still running.

**Functional Requirements (FR)**:

- **FR-004**: The system MUST answer `trellis bg` within 1 second also while the terminal does not read. [Verification Intent: observable → acceptance scenario 1]
- **FR-005**: The system MUST end within 5 seconds when it is told to, also while the terminal does not read, and MUST end what it started as it does at every end. [Verification Intent: observable → acceptance scenario 2]
- **FR-006**: The system MUST NOT wait for the terminal in the place where it takes keys, signals, the requests of `trellis bg` and the ends of Turns and Jobs. [Verification Intent: unobservable as such → unit pin: showing a line returns while the terminal takes nothing]

---

### User Story 3 - A terminal that does not read cannot fill trellis (Priority: P3)

As the operator, I want a Turn that writes without end to be held back when my terminal does not read, so that trellis does not grow without limit while I am not looking.

**Why this priority**: It keeps a guarantee of round 001 — at most 256 lines of a Turn wait — true after story 2. Without it, taking the writing out of the way would let a Turn write as fast as it can into the memory of trellis.

**Independent verification method**: Show a line to a terminal that takes nothing: the line does not count as shown, and so makes no room for another, until the terminal has taken it.

**Acceptance scenarios**:

1. **Given** the terminal takes nothing, **When** a line of a Turn is to be shown, **Then** it counts as shown only when the terminal has taken it.

**Functional Requirements (FR)**:

- **FR-007**: A line of a Turn MUST make room for a further line only when the terminal has taken it. [Verification Intent: unobservable through the screen → unit pin on the screen]

### Edge Cases

- **EC-001**: When the terminal never reads again, a Turn that still has lines to show MUST stay open, and trellis MUST still end when told to. [Verification Intent: observable → User Story 2 acceptance scenario 2]
- **EC-002**: When trellis ends while the terminal does not read, it MUST NOT wait longer than 2 seconds for what is still to be shown; what the terminal did not take by then is not shown. [Verification Intent: observable → User Story 2 acceptance scenario 2, by its limit of 5 seconds; unit pin on the screen]
- **EC-003**: When the terminal is gone, not only silent, the system MUST behave as before: its end arrives as an event, and writing to it fails without stopping anything. [Verification Intent: observable → every scenario of round 001 in which the terminal closes]
- **EC-004**: When a Job ends or a notice is due while the terminal does not read, the system MUST keep what happened as it does otherwise, and show the notice when the terminal reads again. [Verification Intent: observable → User Story 2 acceptance scenario 1: the Job is started and kept while nothing can be shown]

## Requirements *(required)*

> Each user story's dedicated FR / NFR are listed directly under the story; this section keeps only what spans several stories.

### Global Requirements

#### Functional Requirements

- **FR-008**: When the terminal reads as usual, the system MUST show the same things in the same order as before this round. [Verification Intent: observable → every scenario of rounds 001 and 004 stays green, unchanged]

#### Non-Functional Requirements

- **NFR-001**: The gate MUST pass on macOS and on Linux on the same commit. [Verification Intent: observable → the gate on both systems]

### Key Entities

- **A terminal that does not read**: takes nothing of what is written to it for a while.
- **Waiting lines**: the lines of a Turn that have been read from it and not yet taken by the terminal; at most 256.
- **The limit for what a Turn left behind**: 5 seconds in which the output of a process left behind by an ended Turn is still shown.

## Success Criteria *(required)*

### Measurable Outcomes

- **SC-001**: Of a reply of 600 lines, 600 are on the screen after the terminal did not read for 2 seconds; before the round, 261. [Verification Intent: observable → User Story 1 acceptance scenario 1]
- **SC-002**: While the terminal does not read, `trellis bg` returns in under 1 second; before the round, not within 10. [Verification Intent: observable → User Story 2 acceptance scenario 1]
- **SC-003**: While the terminal does not read, trellis ends within 5 seconds of being told to; before the round, not within 5. [Verification Intent: observable → User Story 2 acceptance scenario 2]
- **SC-004**: With each repair of this round taken away, a check of this round fails. [Verification Intent: observable → eight runs, each with one repair undone]
- **SC-005**: Of a reply of 600 lines, 600 are on the screen when the terminal reads 6,000 bytes a second; with the first form of this round's repair, 436. [Verification Intent: observable → User Story 1 acceptance scenario 4]

## Assumptions

- How long a real terminal stays without reading, and by what — scrolling back, selecting, a slow connection — is not measured in this round. The checks stop reading the pseudo-terminal, which is what all of these come to for the program that writes.
- A Turn that is held back by a terminal that does not read waits as long as that lasts. There is no limit of time after which trellis gives up the lines or the Turn: nothing is to be lost, and the operator can end trellis.
- What is shown besides the lines of a Turn — notices, the status line, the input line — is small and comes only with an event; it waits without a limit of its own while the terminal does not read.
- The third item of issue #9 stays in T3.
