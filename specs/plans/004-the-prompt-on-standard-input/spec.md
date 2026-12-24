# Functional Spec: The prompt on standard input

**Plan Package**: `specs/plans/004-the-prompt-on-standard-input`

**Created Date**: 2026-12-24

**Status**: Draft

**Input**: User description: "請用 AIxBDD 流程關閉 issue #9 的第一項". Issue #9 is *Three weaknesses to repair*; its first item is *The prompt is given to `tellme` as an argument of the command line*. It is task T6 in `STATUS.md`.

Names follow the [domain model](../../../docs/domain-model/trellis.modelith.md): a **Turn** is one whole run of `tellme`; a **Prompt** is the input of one Turn, from the operator or, as a **WakePrompt**, from the **Report** of a **Job**.

This round changes how a Prompt reaches `tellme` (MODIFY of existing behaviour: FR-002 and NFR-002 of round 001 stay, and are now kept for long prompts and against other users of the machine), and adds what happens to a Prompt that is longer than `tellme` takes (ADD). `tellme` itself is not changed.

## User Scenarios & Testing *(required)*

### User Story 1 - A long prompt arrives whole (Priority: P1)

As the operator, I want to send a long text — a pasted log, a file — as one prompt, so that the agent reads all of it and I do not lose what I pasted.

**Why this priority**: Today a prompt over 128 KiB cannot be sent on Linux: the Turn is not started, and the input line is already empty. Losing what the operator typed or pasted is the worst thing an input line can do.

**Independent verification method**: With the stand-in for `tellme`, paste a text of 300,000 characters and send it; read the prompt the stand-in recorded: it is the pasted text, character for character.

**Acceptance scenarios**:

1. **Given** an open conversation, **When** the operator pastes a text of 300,000 characters and sends it, **Then** exactly one Turn runs, and its prompt is exactly that text.
2. **Given** an open conversation, **When** the operator sends a prompt that begins with dashes, or holds line breaks, wide characters or characters a shell would act on, **Then** the Turn's prompt is exactly the typed text, as before.
3. **Given** a Job has ended, **When** its Report is delivered, **Then** the WakePrompt reaches the agent whole, as before.

**Functional Requirements (FR)**:

- **FR-001**: The system MUST give every Prompt to `tellme` on its standard input, and MUST NOT put any part of a Prompt into the arguments of the command. [Verification Intent: observable → acceptance scenarios 1 and 2; User Story 3 acceptance scenario 1]
- **FR-002**: A Prompt of up to 1,048,576 bytes MUST reach `tellme` unchanged: every byte, in order. [Verification Intent: observable → acceptance scenario 1; User Story 2 acceptance scenario 2]
- **FR-003**: A WakePrompt MUST go the same way as an operator's Prompt. [Verification Intent: observable → acceptance scenario 3]

---

### User Story 2 - A prompt that is too long is not sent, and not lost (Priority: P2)

As the operator, I want trellis to tell me when a prompt is longer than the agent takes, and to leave my text where it is, so that the agent never works on half of what I sent without either of us knowing.

**Why this priority**: `tellme` reads at most 1,048,576 bytes from its standard input and silently drops the rest. Without this story the failure of story 1 would only move from 128 KiB to 1 MiB and become invisible. It is second because it needs the way of story 1.

**Independent verification method**: Paste a text of 1,048,577 characters and send it: no Turn runs, the screen says that the prompt is too long, and the text is still on the input line. Delete one character and send again: one Turn runs with the remaining 1,048,576 characters.

**Acceptance scenarios**:

1. **Given** an open conversation, **When** the operator sends a prompt of 1,048,577 bytes, **Then** no Turn runs, a notice says that the prompt is too long and gives its size and the limit, and the whole text stays on the input line.
2. **Given** that refused prompt on the input line, **When** the operator deletes its last character and sends it, **Then** exactly one Turn runs, and its prompt is exactly the remaining 1,048,576 bytes.

**Functional Requirements (FR)**:

- **FR-004**: The system MUST NOT start a Turn for an operator's Prompt of more than 1,048,576 bytes. [Verification Intent: observable → acceptance scenario 1]
- **FR-005**: When it refuses such a Prompt, the system MUST say so in the conversation, with the size of the Prompt and the limit, both in bytes. [Verification Intent: observable → acceptance scenario 1]
- **FR-006**: When it refuses such a Prompt, the system MUST leave the whole text on the input line, so that the operator can shorten and send it. [Verification Intent: observable → acceptance scenario 2]

---

### User Story 3 - Other users of the machine cannot read a prompt (Priority: P3)

As the operator, I want what I send to the agent, and what a Job's Report carries, to stay out of the list of processes, so that other users of the machine cannot read it.

**Why this priority**: It closes the last way around NFR-002 of round 001. It matters only on a machine that others use, and it comes for free with story 1.

**Independent verification method**: Hold a Turn open and read the command line of its process as `ps` shows it: the prompt is not in it.

**Acceptance scenarios**:

1. **Given** a Turn is running for an operator's Prompt, **When** somebody reads the command line of the Turn's process, **Then** it does not hold the Prompt.
2. **Given** a Turn is running for the Report of a Job, **When** somebody reads the command line of the Turn's process, **Then** it does not hold the WakePrompt.

**Functional Requirements (FR)**:

- **FR-007**: While a Turn runs, the command line of its process MUST NOT hold any part of its Prompt. [Verification Intent: observable → acceptance scenarios 1 and 2]

### Edge Cases

- **EC-001**: When a Prompt is exactly 1,048,576 bytes, the system MUST send it. [Verification Intent: observable → User Story 2 acceptance scenario 2]
- **EC-002**: When a Prompt holds characters of more than one byte, the limit MUST count bytes, not characters. [Verification Intent: unobservable through the screen at a reasonable cost → unit pin on the count]
- **EC-003**: When `tellme` ends before it has read the whole Prompt, the system MUST treat the Turn as it treats any Turn that ended, and MUST NOT stop or hang. [Verification Intent: unobservable through the stand-in of the scenarios, which reads its prompt before it does anything → unit pin: a `tellme` that ends at once, given a Prompt of the limit's size]
- **EC-004**: When a Turn is given a long Prompt, the system MUST go on showing replies, taking keys and answering `trellis bg` while the Prompt is handed over. [Verification Intent: unobservable at a reasonable cost → unit pin: starting a Turn returns before a Prompt that nobody reads is written]
- **EC-005**: When a Prompt is too long and other Prompts or Reports wait, the system MUST leave them as they are. [Verification Intent: observable → User Story 2 acceptance scenario 1: no Turn runs and nothing is queued]

## Requirements *(required)*

> Each user story's dedicated FR / NFR are listed directly under the story; this section keeps only what spans several stories.

### Global Requirements

#### Functional Requirements

- **FR-008**: The system MUST work with `tellme` as it is. [Verification Intent: observable → every acceptance scenario runs with a stand-in that takes the Prompt as the measured `tellme` does; `research.md` holds the measurement]

#### Non-Functional Requirements

- **NFR-001**: The gate MUST pass on macOS and on Linux on the same commit. [Verification Intent: observable → the gate on both systems]

### Key Entities

- **Prompt**: the input of one Turn. Its size is counted in bytes.
- **The limit**: 1,048,576 bytes, what `tellme` reads from its standard input.
- **Input line**: where the operator's text is until it is sent — and where it stays when it is refused.

## Success Criteria *(required)*

### Measurable Outcomes

- **SC-001**: A prompt of 300,000 characters and one of 1,048,576 characters each arrive at the stand-in with 100% of their bytes, in order. [Verification Intent: observable → User Story 1 acceptance scenario 1; User Story 2 acceptance scenario 2]
- **SC-002**: For a prompt of 1,048,577 bytes, 0 Turns run and 0 characters of the text are lost. [Verification Intent: observable → User Story 2 acceptance scenarios 1 and 2]
- **SC-003**: In 100% of the Turns of the acceptance runs, `tellme` is called without a prompt among its arguments. [Verification Intent: observable → the stand-in refuses and records every other call]

## Assumptions

- The limit is what `tellme` does today, measured in this round. Should `tellme` change it, trellis is changed in a round of its own.
- A WakePrompt is always far below the limit: it repeats at most 2,000 bytes of a command and 2,000 bytes of output. It is therefore not refused, and no requirement covers a WakePrompt that is too long.
- `tellme` removes blanks from both ends of a prompt, on standard input as it did for an argument. What the agent reads of the ends of a prompt is therefore unchanged by this round.
- Prompts that waited when trellis ended are shown at the next start and not run (round 001); this round changes nothing there.
- The other two items of issue #9 stay in T3.
