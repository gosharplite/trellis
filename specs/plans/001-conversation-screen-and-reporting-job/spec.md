# Functional Spec: The conversation screen and one background job that reports

**Plan Package**: `specs/plans/001-conversation-screen-and-reporting-job`

**Created Date**: 2026-12-24

**Status**: Draft

**Input**: User description: "Use AIxBDD process to close issue #1 of this repository. Don't stop if possible." Issue #1 is *Round 001 (T2): the conversation screen plus one background job that reports*; the design record is `gosharplite/tellme` issue #216.

Names follow the [domain model](../../../docs/domain-model/trellis.modelith.md): a **Turn** is one whole run of `tellme`; a **Report** is what a **Job** has to tell; a **WakePrompt** is the **Prompt** trellis writes for a Report. This is the first round, so everything here is new behaviour (ADD).

## User Scenarios & Testing *(required)*

### User Story 1 - Talk with the agent on one screen (Priority: P1)

As the operator, I want to start trellis in the shell where I chose my workspace, type prompts and read the replies there, so that my conversation with a tellme agent has one lasting place.

**Why this priority**: Every other story shows its result on this screen and in this conversation. Without it there is nowhere for a report to appear.

**Independent verification method**: With a stand-in `tellme`, start trellis in a terminal, type a prompt, and see that one Turn ran with exactly that text and that its reply is on the screen.

**Acceptance scenarios**:

1. **Given** the operator's workspace set-up has chosen a workspace, **When** the operator starts trellis, **Then** the conversation screen opens on that workspace with an input line, and no Turn runs by itself.
2. **Given** an open conversation, **When** the operator types a prompt and presses Enter, **Then** exactly one Turn runs on that workspace with exactly the typed text, and its reply appears after the prompt.
3. **Given** a Turn is running, **When** the agent makes progress, **Then** the progress appears on the screen before the Turn has ended.
4. **Given** a Turn fails, **When** it ends, **Then** the screen says that it failed, with its exit code and its reason, and the conversation goes on.
5. **Given** the operator has typed half a prompt, **When** a reply or a notice appears, **Then** the typed text stays whole on the input line and is sent whole.
6. **Given** no workspace is chosen, or there is no terminal, **When** trellis is started, **Then** it refuses with a one-line message and a non-zero exit code.

**Functional Requirements (FR)**:

- **FR-001**: The system MUST open the conversation screen on the workspace named by the environment of the shell, and MUST NOT run a Turn before the operator has typed a prompt. [Verification Intent: observable → acceptance scenario 1]
- **FR-002**: The system MUST run exactly one Turn on the MainWorkspace for each typed prompt, with exactly the typed text. [Verification Intent: observable → acceptance scenario 2]
- **FR-003**: The system MUST show each prompt and its reply in the conversation, in the order the Turns ran. [Verification Intent: observable → acceptance scenario 2]
- **FR-004**: The system MUST show a Turn's progress while the Turn runs. [Verification Intent: observable → acceptance scenario 3]
- **FR-005**: When a Turn fails, the system MUST show that it failed, with its exit code and what `tellme` said, and MUST accept further prompts. [Verification Intent: observable → acceptance scenario 4]
- **FR-006**: The system MUST keep the text on the input line unchanged when anything appears in the conversation. [Verification Intent: observable → acceptance scenario 5]
- **FR-007**: The system MUST refuse to start, with a one-line message and a non-zero exit code, when no workspace is named, when the named workspace is not a folder, and when it has no terminal. [Verification Intent: observable → acceptance scenario 6]

---

### User Story 2 - A background job reports by itself (Priority: P2)

As the operator, I want a command the agent put in the background to start a Turn when it ends, so that the agent handles the result without my typing anything.

**Why this priority**: This is what trellis exists for. It comes second only because the reply to a Report needs the screen of story 1.

**Independent verification method**: In a Turn, start a Job that ends later; type nothing; see the Turn that handles its Report and the reply on the screen.

**Acceptance scenarios**:

1. **Given** a Turn is running, **When** the agent runs `trellis bg <command>`, **Then** it gets a job number at once and the Turn can end while the Job runs.
2. **Given** a Job is running and no Turn is, **When** the Job ends, **Then** a Turn starts without the operator typing, its prompt says in the first line that it is the report of that Job and not user input, and its reply appears on the screen.
3. **Given** a Job has ended with a failure, **When** its Report is delivered, **Then** the WakePrompt gives the exit code and where the Job's output is.
4. **Given** no trellis is running, **When** somebody runs `trellis bg <command>`, **Then** it fails with a one-line message and a non-zero exit code and starts nothing.

**Functional Requirements (FR)**:

- **FR-008**: The system MUST give an Agent the TrellisCommand `trellis bg <command>`, which starts the command as a Job and returns the Job's number while the Job runs. [Verification Intent: observable → acceptance scenario 1]
- **FR-009**: The system MUST run a Job in the folder and with the environment of the caller, and MUST keep all of its output in a file. [Verification Intent: observable → acceptance scenario 3]
- **FR-010**: When a Job ends, the system MUST deliver its Report as a Turn on the MainWorkspace without the operator typing, and show the reply. [Verification Intent: observable → acceptance scenario 2]
- **FR-011**: The first line of a WakePrompt MUST say that it is the report of a named Job and not user input. [Verification Intent: observable → acceptance scenario 2]
- **FR-012**: A WakePrompt MUST give the Job's number, its command, how it ended, and the path of its output file, and MUST include the output itself when it is short. [Verification Intent: observable → acceptance scenario 3]
- **FR-013**: The system MUST show a notice in the conversation when a Job starts and when it ends. [Verification Intent: observable → acceptance scenario 2]
- **FR-014**: `trellis bg` MUST fail with a one-line message and a non-zero exit code, and start nothing, when no trellis can be reached. [Verification Intent: observable → acceptance scenario 4]

**Non-Functional Requirements (NFR)**:

- **NFR-001**: `trellis bg` MUST return in under 1 second, however long the Job runs. [Verification Intent: observable → acceptance scenario 1]

---

### User Story 3 - My prompt goes first, one Turn at a time (Priority: P3)

As the operator, I want my prompts and the Reports to take their turns in a fixed order, so that nothing interrupts the agent, my words never wait behind Reports, and no Report is lost in another.

**Why this priority**: Order matters only once both sources of prompts exist.

**Independent verification method**: Hold a Turn open, let two Jobs end and type a prompt; release the Turn and read the order of the next three Turns.

**Acceptance scenarios**:

1. **Given** a Turn is running, **When** two Jobs end and then the operator types a prompt, **Then** the running Turn is not disturbed, and afterwards three Turns run one after another: the prompt, then the two Reports in the order they arrived.
2. **Given** a Turn that handles a Report is running, **When** the operator types a prompt, **Then** that Turn runs to its end before the prompt's Turn starts.

**Functional Requirements (FR)**:

- **FR-015**: The system MUST run at most one Turn on the MainWorkspace at any moment. [Verification Intent: observable → acceptance scenario 1]
- **FR-016**: When a Turn has ended, the system MUST take the oldest waiting operator Prompt next, and only when none waits the oldest waiting Report. [Verification Intent: observable → acceptance scenario 1]
- **FR-017**: The system MUST give each Report a Turn of its own. [Verification Intent: observable → acceptance scenario 1]
- **FR-018**: A prompt typed while a Turn runs MUST NOT interrupt that Turn, whichever source the Turn has. [Verification Intent: observable → acceptance scenario 2]
- **FR-019**: The screen MUST show whether a Turn is running and how many Prompts and Reports are waiting. [Verification Intent: observable → acceptance scenario 1]

---

### User Story 4 - Close the terminal, and start again knowing what was cut off (Priority: P4)

As the operator, I want everything trellis started to end with my terminal, and the next start to tell me and the agent what was cut off, so that nothing runs unseen and nothing is silently lost.

**Why this priority**: It protects the operator from the side effects of the first three stories and builds on all of them.

**Independent verification method**: Close the terminal with a Turn and a Job running; see that no process is left; start trellis again and see what it shows and what it runs.

**Acceptance scenarios**:

1. **Given** a Turn and a Job are running, **When** the terminal closes, **Then** no process of trellis, of the Turn or of the Job is left, and the StateFolder lists the Job as cut off.
2. **Given** a Job was cut off, **When** trellis starts again on that workspace, **Then** the screen names the cut-off Job, and neither the Job nor any Turn runs by itself.
3. **Given** trellis has started again after a Job was cut off, **When** the operator's first prompt has been answered, **Then** the agent gets the Report that the Job was cut off, in a Turn of its own.
4. **Given** a prompt was still waiting when the terminal closed, **When** trellis starts again, **Then** the screen shows that prompt as not run, and it is not run.
5. **Given** a live trellis serves a workspace, **When** a second trellis is started on it, **Then** the second refuses with a one-line message and a non-zero exit code, and the first goes on.

**Functional Requirements (FR)**:

- **FR-020**: When its terminal closes, or the operator leaves, the system MUST end the running Turn and every running Job, and then itself. [Verification Intent: observable → acceptance scenario 1]
- **FR-021**: The StateFolder MUST keep, after trellis has ended, every Job with how it ended or that it was cut off, and the Prompts and Reports that were still waiting. [Verification Intent: observable → acceptance scenario 1]
- **FR-022**: At a start, the system MUST NOT run a cut-off Job again and MUST show the operator which Jobs were cut off. [Verification Intent: observable → acceptance scenario 2]
- **FR-023**: A cut-off Job, and an ended Job whose Report was still waiting, MUST be reported to the agent after the operator's first prompt has been answered, not before. [Verification Intent: observable → acceptance scenario 3]
- **FR-024**: An operator Prompt that was waiting when trellis ended, and any Prompt or Report whose Turn was running then, MUST be shown at the next start and MUST NOT be run again by the system. [Verification Intent: observable → acceptance scenario 4]
- **FR-025**: The system MUST refuse to start on a MainWorkspace that a live trellis serves. [Verification Intent: observable → acceptance scenario 5]

---

### Edge Cases

- **EC-001**: When the operator presses Enter on an empty line, the system MUST run nothing. [Verification Intent: observable → User Story 1 acceptance scenario 2]
- **EC-002**: When the operator pastes text with several lines, the system MUST take it as one prompt with its line breaks. [Verification Intent: observable → User Story 1 acceptance scenario 2]
- **EC-003**: When a reply, a progress line or a Job's command holds terminal control sequences, the system MUST show its text without obeying them. [Verification Intent: observable → User Story 1 acceptance scenario 5]
- **EC-004**: When a process started in a Turn outlives that Turn and keeps its output open, the system MUST still end the Turn and go on. [Verification Intent: observable → User Story 3 acceptance scenario 1]
- **EC-005**: When `trellis bg` is given a command that cannot be started, the system MUST say so with a non-zero exit code and make no Job. [Verification Intent: observable → User Story 2 acceptance scenario 4]
- **EC-006**: When a Job is ended by a signal, its WakePrompt MUST say so instead of giving an exit code. [Verification Intent: observable → User Story 2 acceptance scenario 3]
- **EC-007**: When a trellis was killed without being able to write its state, the next start MUST treat the Jobs it was running as cut off, and MUST tell the operator and the agent that they may still be running. [Verification Intent: observable → User Story 4 acceptance scenario 2]
- **EC-008**: When the operator asks to leave while a Turn or a Job is running, the system MUST say what would be ended and leave only when asked again. When another Turn or Job has started since, it MUST say so again first. [Verification Intent: observable → User Story 4 acceptance scenario 1]
- **EC-009**: When the kept state cannot be read, the system MUST refuse to start, name the file, and leave the file as it is. [Verification Intent: observable → User Story 4 acceptance scenario 2]
- **EC-010**: When a line of a Job's output looks like a line of the WakePrompt itself, the WakePrompt MUST still show it as output. [Verification Intent: unobservable → unit pin]
- **EC-011**: When the Turn of a Report fails, the system MUST keep the Report and deliver it again after an operator's Prompt has been answered, not before. [Verification Intent: observable → User Story 2 acceptance scenario 2]
- **EC-012**: When something in a Turn or a Job asks a question on the terminal, it MUST find no terminal and so end or go on, instead of waiting for ever. [Verification Intent: observable → User Story 2 acceptance scenario 2]

## Requirements *(required)*

> Each user story's dedicated FR / NFR are listed directly under the story; this section keeps only what spans several stories.

### Global Requirements

#### Functional Requirements

- **FR-026**: The system MUST work with `tellme` as it is, through its command line and its workspace only. [Verification Intent: observable → User Story 1 acceptance scenario 2]

#### Non-Functional Requirements

- **NFR-002**: What trellis keeps (its state, the Jobs' output) and the way to reach a running trellis MUST be closed to other users of the machine. [Verification Intent: unobservable → unit pin on the permissions]
- **NFR-003**: The automated checks MUST use a stand-in for `tellme` and make no network or model call. [Verification Intent: observable → every acceptance scenario runs with the stand-in]

### Key Entities

- **Trellis**: the long-lived process that owns the terminal and serves one MainWorkspace.
- **Prompt**: the input of one Turn, from the operator or, as a WakePrompt, from a Report.
- **Queue**: the Prompts waiting for a Turn.
- **Job**: a command put in the background with `trellis bg`; running, ended or cut off.
- **Report**: what a Job has to tell: that it ended and how, or that it was cut off.
- **StateFolder**: where trellis keeps Jobs, their output and waiting Prompts.

## Success Criteria *(required)*

### Measurable Outcomes

- **SC-001**: For 100% of typed prompts, exactly one Turn runs and its reply is shown. [Verification Intent: observable → User Story 1 acceptance scenario 2]
- **SC-002**: For 100% of ended Jobs, a Turn that handles the Report starts with no keystroke by the operator. [Verification Intent: observable → User Story 2 acceptance scenario 2]
- **SC-003**: Over all acceptance runs, no two Turns on one MainWorkspace overlap. [Verification Intent: observable → User Story 3 acceptance scenario 1]
- **SC-004**: 5 seconds after the terminal has closed, no process that trellis started is left. [Verification Intent: observable → User Story 4 acceptance scenario 1]

## Assumptions

- One operator uses one terminal; two terminals are two independent conversations on two workspaces.
- The operator's workspace set-up puts the workspace, the provider and everything else `tellme` needs into the environment of the shell.
- A process that a Job or a Turn deliberately detaches into a session of its own is outside "every running Job": the shell alone is enough for work with nothing to report.
- How an Agent learns that `trellis bg` exists is a matter of the workspace's own instructions; trellis does not write into them.
- Limits on waiting Reports and on a flooding Job, Jobs that report many times, timers, sub-agents, workflows and outside sources of Reports are later rounds.
- The rule of use stays: a workspace is driven by trellis or by a bare `tellme`, not by both at once.
