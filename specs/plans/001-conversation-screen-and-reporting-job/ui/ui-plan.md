# Terminal / TUI & Frame Prototype Planning

## Interface Scope

- Target system interface: `trellis`, the conversation screen
- medium: `terminal`
- Requirement source: User Stories 1 to 4; FR-001 to FR-007, FR-013, FR-019, FR-022, FR-024; EC-001 to EC-003, EC-008
- Upstream basis: `spec.md`, `features/acceptance/*.feature`
- Output sequence: this plan first, then the frames in `ui/screens/*.txt`

## Terminal Visual Direction

- Style source: `gosharplite/tellme` issue #216, open question 8 — "a scrolling conversation with one input line (enough for the first slice)".
- Style conclusion this time: a scrolling conversation in the terminal's own scrollback, not a full-screen interface. Below it stay two lines: a status line and the input line.
- Visual focus: who speaks. `›` marks the operator's prompt, `◆` a notice of trellis about a job, `✗` a failure. Replies have no mark. Progress is dim.
- Aesthetic principles: meaning is carried by the mark and the words, never by colour alone. The terminal's own selection, copy and scrollback keep working.

## Screens & Flows

### 1. `Start`

- Corresponding frame file: `ui/screens/entry.txt`
- Main purpose: shows which workspace is served and that trellis is ready
- Entry condition: `trellis` is started in a shell with a chosen workspace
- Primary operation keys: type text, `Enter`, `Ctrl+D`
- Success transitions: `Enter` with text → `Turn running`
- Error feedback: a start that is refused opens no screen; one line on standard error

### 2. `Turn running`

- Corresponding frame file: `ui/screens/10-turn-running.txt`
- Main purpose: shows the prompt, the live progress, and what waits
- Entry condition: a turn has started, for a prompt or for a report
- Primary operation keys: type the next prompt, `Enter` queues it
- Success transitions: the turn ends → `Reply`, or the next waiting turn
- Error feedback: the turn fails → a `✗` line with the exit code, below what `tellme` said

### 3. `A job reports`

- Corresponding frame file: `ui/screens/20-job-reports.txt`
- Main purpose: shows a job's start, its end, and the turn that handles its report
- Entry condition: a job of this trellis has started or ended
- Primary operation keys: the same as in every frame
- Success transitions: the report's turn ends → `Ready`, or the next waiting turn
- Error feedback: a job that failed is a notice with its exit code, not a failure of trellis

### 4. `Started again`

- Corresponding frame file: `ui/screens/30-started-again.txt`
- Main purpose: says what was cut off and what was not run, before anything runs
- Entry condition: trellis starts on a workspace where jobs, prompts or reports were left
- Primary operation keys: the same as in every frame
- Success transitions: the first prompt's turn ends → the turns of the reports that were kept
- Error feedback: none of its own

### 5. `Asked to leave`

- Corresponding frame file: `ui/screens/40-leaving.txt`
- Main purpose: says what would be ended before the operator loses it
- Entry condition: `Ctrl+D` on an empty input line while a turn or a job is running
- Primary operation keys: `Ctrl+D` again leaves; any other key stays
- Success transitions: `Ctrl+D` → trellis ends what runs and gives the terminal back
- Error feedback: none

## Keybinding Map

| Key | Action | Target Frame | Expected Result |
| --- | --- | --- | --- |
| `Enter` | Send the input line | `10-turn-running` | the prompt's turn starts, or the prompt waits; an empty line does nothing |
| text, paste | Insert at the cursor | the same frame | pasted line breaks are kept and shown as `↵` |
| `←` `→` `Home` `End`, `Ctrl+A` `Ctrl+E` | Move the cursor | the same frame | — |
| `Backspace` `Delete` | Delete one character | the same frame | — |
| `Ctrl+U` `Ctrl+K` `Ctrl+W` | Delete to the start, to the end, one word back | the same frame | — |
| `Ctrl+C` | Clear the input line | the same frame | a running turn is not touched |
| `Ctrl+D` | Leave, on an empty line | `40-leaving` or the end | asks once more when something is running |

## State Transition List

1. `ready` --`Enter` with text--> `turn running`
2. `turn running` --`Enter` with text--> `turn running` (one more prompt waits)
3. `turn running` --turn ends, a prompt waits--> `turn running` (the oldest prompt)
4. `turn running` --turn ends, only reports wait--> `turn running` (the oldest report)
5. `turn running` --turn ends, nothing waits--> `ready`
6. `ready` --a job ends--> `turn running` (its report)
7. `ready` or `turn running` --`Ctrl+D`, something runs--> `asked to leave` --`Ctrl+D`--> end
8. any --the terminal closes--> end

## Interaction & Fake Data Principles

- Fake data strategy: one invented workspace, `garden`, and one invented check that fails
- Interaction principles: every frame accepts typing; nothing that arrives moves or changes the input
- Content principles: frames hold only what the terminal shows

## States & Information Disclosure

- User-visible information: the workspace's folder name, prompts, progress, replies, job numbers with their commands and exit codes, how many prompts and reports wait
- Information that must be hidden: the text of a WakePrompt (its notice stands for it), the state folder's internals, the environment
- Main UI states: ready, turn running, asked to leave
- Role or permission differences: none, one operator

## Validation & Error Feedback

- Input validation: an empty line is not sent
- State conflict handling: a prompt sent while a turn runs is shown as waiting
- User-understandable error messages: one line, what is wrong and where, for example `trellis: no workspace: TELL_ME_HOME is not set`

## Prototype Output Planning

- Entry frame: `ui/screens/entry.txt`
- Planned output files: `entry.txt`, `10-turn-running.txt`, `20-job-reports.txt`, `30-started-again.txt`, `40-leaving.txt`
- Frame transition principles: one continuous conversation; a frame is a moment of it, not another screen
- Review goal: read the five frames in order and follow one job from its start to its report, and through a closed terminal

## Terminal Implementation Split Suggestions

- Pane / component split: conversation (written once, then the terminal's), status line, input line
- Shared components or blocks: one place that clears the two lines, writes above them and draws them again
- Dependencies on backend contracts: `tellme`'s standard output is the reply, its standard error the progress
- Acceptance focus: the input line survives every arrival; the marks tell the operator's words from a report
