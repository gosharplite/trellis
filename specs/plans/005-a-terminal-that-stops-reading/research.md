# Technical Research: A terminal that stops reading

Everything below was measured on 2026-12-24 on the Mac (macOS 27.2.1, arm64; `rustc` 1.100.1), on `main` at `890dbbd` — the program as it was before this round — and on this round's branch. No statement here is about `tellme`: the checks use its stand-in, and nothing in how `tellme` is called changes.

The three mandatory questions of this skill (ends, BDD runner, test strategy) were decided in round 001 and stand. No gap of this research changes a requirement, so `/axb-clarify` was not entered.

## Decision 1: The failure, seen again, and its two causes

- **Decision**: The item is two faults with one trigger. They are repaired separately (Decisions 2 and 3), and each repair is shown to matter by itself (Decision 6).
- **Seen again on today's program**, with the built program in a pseudo-terminal whose other end reads nothing for 2 seconds after Enter:

  | Reply of the stand-in | Lines on the screen afterwards |
  | --- | --- |
  | 600 lines of 90 characters | 261 or 262, in 5 runs of 5; then `ready` |
  | 1,000, 1,500 and 3,000 such lines | all of them |

  The long replies are not lost because their process cannot end while the terminal does not read: its own pipe is full, so it waits. The fault needs a reply that the process can write to its end while the terminal is still not reading — up to what a pipe holds beyond the lines trellis lets wait.
- **Cause of the lost lines** (`src/process.rs`, the thread that waits for a turn's last output): trellis lets 256 lines of a turn wait to be shown; with the 257th the readers of the turn wait for room. When the turn's process has ended, a timer takes 500 ms without a further line for the end of the output. Readers that wait for room pass on no line, so the timer fires while they still hold lines, the turn is ended, and what comes after is dropped as "output of a process the turn left behind".
- **Cause of the standstill** (`src/screen.rs`, `write`): the loop that takes every event — keys, signals, the requests of `trellis bg`, the ends of turns and jobs — writes to the terminal itself and waits until the terminal has taken it.
- **Alternatives considered**:
  - One repair for both: taking the writing out of the loop does not repair the timer (Decision 6, second row), and repairing the timer does not let the loop go on.

## Decision 2: Waiting for room is not silence

- **Decision**: A reader of a turn says so while it waits for room. The timer for a turn's last output then looks at two things after each 500 ms: whether a line was passed on, and whether a reader is held back.
  - A line was passed on: something still writes. This goes on until the limit of 5 seconds, as before.
  - No line, and no reader held back: silence. The turn has ended, as before.
  - **No line, and a reader held back: the screen takes nothing. The time is not counted, neither as silence nor against the limit.**
- **Rationale**: only the third case is new, and it is exactly the one that lost lines. The limit keeps its purpose: a process that a turn left behind and that writes without end still cannot keep the turn open, because its lines are being shown and so the limit runs.
- **Alternatives considered**:
  - Never ending a turn while a reader is held back: tried first, and wrong. A writer left behind is faster than the screen, so a reader is held back nearly all the time, and the turn would never end (Decision 6, first row).
  - A longer silence (say 5 seconds instead of 500 ms): the same loss for a longer pause, and every turn that leaves something behind would end later.

## Decision 3: A thread of its own writes to the terminal

- **Decision**: `Screen` hands what is to be shown to a thread that does nothing but write it, in the order it was handed over. The loop never waits for the terminal.
- **Rationale**: it is the smallest change that lets the loop go on: what is shown, and in which order, stays the same, because the bytes are made by the loop as before and written by one thread, one piece after the other.
- **Alternatives considered**:
  - Writing without waiting, piece by piece from the loop: the loop would need to know when the terminal takes more, which is one more source of events with the same effect.
  - Dropping what cannot be written: lines of a reply would be lost again, now on purpose.

## Decision 4: A line makes room when the terminal has taken it

- **Decision**: With each line of a turn, the screen is given something to do when the terminal has taken that line: it tells the loop, and the loop then lets the turn's reader go on by one line. Until now the loop did that itself, right after writing.
- **Rationale**: after Decision 3 the loop is never held up, so "after writing" would mean "at once", and a turn could write into trellis as fast as it can while the terminal does not read. Counting a line as shown only when it is taken keeps the limit of round 001: at most 256 lines of a turn wait, wherever they wait.
- **Alternatives considered**:
  - A limit on what the writing thread may hold: it would hold back notices and the input line together with a turn's lines, and they are not what grows.

## Decision 5: The end of trellis waits 2 seconds for the terminal, and no longer

- **Decision**: When trellis ends, it hands over the last piece — taking away the status line and the input line — and waits up to 2 seconds for the thread to have written everything. Then it gives the terminal back and ends, whatever was written.
- **Rationale**: an ordinary end shows everything, as before: the terminal takes it at once. A terminal that does not read must not keep trellis from ending (FR-005). What it had not taken by then is not shown; the conversation is in `tellme`'s history, not on the screen.
- With the 2 seconds trellis gives what it started before it forces it to end, an end takes at most about 4 seconds while the terminal does not read; the requirement says 5.
- **Alternatives considered**:
  - Not waiting at all: the last lines of an ordinary end could be missing when the thread has not come to them yet.

## Decision 6: Each repair is shown to matter

- **Decision**: Each repair is taken away once, alone, and a check of this round is run: it must fail. Everything changed for a run is taken back.
- **Result on the Mac, 2026-12-24:**

  | What was done | Check | Result |
  | --- | --- | --- |
  | A turn is never ended while a reader is held back (the first version of Decision 2) | unit test: a writer left behind, its lines taken slower than they come | failed: `the turn was kept open by what it left behind` |
  | A reader that waits for room counts as silence again, with the writing thread in place | unit test: a turn whose lines nobody takes for two seconds; the scenario of 600 lines | failed: `left: 256, right: 600`; `262 of 600 lines are on the screen` |
  | The loop writes to the terminal itself again | the scenarios of `trellis bg` and of ending while the terminal does not read | failed: `waited 10s for: the agent's command to return`; `waited 5s for: trellis to end` |
  | A line counts as shown when it is handed over | unit test of the screen | failed: `shown before it was taken` |
  | The end waits for the terminal without a limit | the scenario of ending while the terminal does not read | failed: `waited 5s for: trellis to end` |

## Decision 7: A terminal that does not read, in the checks

- **Decision**: The harness can stop reading the pseudo-terminal of a scenario and go on later. The screen is then judged when the last line that is expected has arrived and the turn is over, or after 10 seconds by what is there.
- **Rationale**: for the program that writes, a terminal that is busy and a reader that does not read are the same: the write waits. A first version of the check judged the screen as soon as the status line said `ready`, and read the `ready` from before the prompt: a check has to wait for what belongs to its own turn.
- The harness keeps 12,000 lines of what scrolled away, where it kept 2,000, so that every line of a long reply can be looked for.

## What is not known

- Which everyday things make a real terminal stop reading, and for how long: scrolling back in a terminal multiplexer, a selection, a slow connection. Not measured. The item's review saw the failure with a pause of 0.7 seconds.
- How much a pseudo-terminal keeps unread before the writer has to wait. It differs between the systems; the scenarios write far more than either keeps (3,000 lines of progress, 600 lines of reply).
- Linux: nothing of this round was run there by the session that did it.
- What is shown besides a turn's lines has no limit of its own while the terminal does not read (Decision 4). It comes only with events and is small; a terminal that never reads again while jobs come and go for hours was not tried.
