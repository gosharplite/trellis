# Technical Research: A gate that can be believed

Everything below was measured on 2026-12-24 on the Mac (macOS 27.2.1, arm64, 8 processors; `rustc` 1.100.1), on `main` after the merge of round 002 and on this round's branch. No statement here is about `tellme`: the checks use stand-ins.

The three mandatory questions of this skill (ends, BDD runner, test strategy) were decided in round 001 and stand. The operator asked for issue #6 to be closed together with finding F3; no gap of this research changes a requirement, so `/axb-clarify` was not entered.

## Decision 1: What is known about the unit test's failure, and what is not

- **Decision**: The failure of `process::tests::a_turn_that_writes_without_end_waits_for_the_screen` is treated as what its message says and no more: **no line of the turn arrived in the first 300 ms after its start**. What made a start that slow on the Mac that evening is **not found**, and this round does not claim to have found it.
- **Rationale** — what was measured:

  | Measurement | Result |
  | --- | --- |
  | The failure on `main`, before this round | 7 of 13 runs of `make check` red, always this test, always `left: 0, right: 256`; in bursts |
  | Time from the start of the turn to its first line, the test given a clock for it (taken out again) — quiet machine, 18 runs, alone and with all unit tests | 22 to 30 ms |
  | The same, first run after the test program was built anew | 230 ms |
  | The same under 24 busy loops on 8 processors, 12 runs | 31 to 39 ms in 10 runs; 79 ms and 224 ms in the other two |
  | The same while the features ran twice at the same time, 40 runs | 23 to 56 ms |
  | The same while a copy of the repository was built from nothing, 38 runs | 21 to 55 ms |
  | The whole gate 14 times in a row with that clock in the test | 14 green; every start between 25 and 33 ms |
  | The turn never started or ended early | not seen: in all 123 timed runs a line came, and the child was alive |

  So the time has a long tail: about 25 ms as a rule, and 79, 224 and 230 ms in 3 of 123 runs — up to three quarters of the 300 ms the test allowed. No run crossed 300 ms while it was being timed, and the burst of that evening did not come back.
- **What follows**: a start slower than 300 ms is enough to give exactly the failure seen (Decision 4, first row), and the tail shows that the limit was close. That the 7 red runs were such starts is the likely reading, **not a proven one**. The other reading — a turn that sometimes writes nothing at all — has nothing for it in 123 runs, and the repaired test tells the two apart from now on (Decision 2).
- **Looked for and not found**: a process left over from an earlier run (none existed during the burst); something in the unit tests before this one that could still end a later turn (`end` returns only when it is done, and no thread of it stays behind).
- **Alternatives considered**:
  - Waiting with the repair until the burst comes back by itself: nobody knows when, and meanwhile the gate on the Mac is not believed.

## Decision 2: The unit test waits long for the first line, and briefly for a silence

- **Decision**: The test waits up to 10 s for the first line of the turn and fails with `no line came from the turn` when none comes. After the first line it counts as before: further lines until 300 ms pass without one. It still asks for exactly 256 lines (the first included), and for exactly 1 more after one line was shown. That one further line is an arrival too: since the review of pull request #7 it gets the same 10 s, with `no further line came after one was shown`, and then a silence of 300 ms in which nothing more may come.
- **Rationale**: These are two different things. "The turn has begun to write" depends on how fast the machine starts a process and may take long. "No more lines are coming" is a silence, and 300 ms of it is the sign the test needs. The claim stays as sharp (Decision 4). A turn that never writes now fails with a message of its own, so the next failure says by itself whether lines were late or absent.
- **Alternatives considered**:
  - A longer silence everywhere (say 2 s instead of 300 ms): hides the same failure and makes the test slower by seconds when all is right.
  - Trying the test again when it fails: a second try is what the operator does today by hand; it believes nothing.
  - 10 s: the patience the features already use for everything they wait for (`PATIENCE` in the harness).

## Decision 3: A step that lets something be written down waits until it is written

- **Decision**: The Given `a turn is running that prints without end` waits, after the screen shows the output, until the stand-in has written the number of the printing process down (up to 10 s), and fails naming what it waited for.
- **Rationale** — finding F3, the cause proven: the stand-in starts `yes … &` and writes the number in its next command. The Given ended as soon as the output was on the screen. The When closes the terminal, trellis ends the turn, and the stand-in can be ended between the two commands. The Then reads the numbers once and finds 2, not 3. Brought about on purpose by writing the number half a second late: the old step fails with `too few processes were recorded`, the very message of F3; the new one passes.
- **Scope**: the other three steps that let a scenario write a process number down (`job … has ended and left a process behind`, `a turn has ended and left a process behind in a process group of its own`, `the turn for … will leave a process behind that keeps its output open`) read the number themselves after the run has ended, and so cannot go on without it. Only this Given could.
- **Alternatives considered**:
  - Letting the Then wait for a third number: after the terminal is closed it never comes; the scenario would fail later and less clearly.
  - Dropping the count of at least 3: the count is what keeps the Then from passing when nothing was recorded (FR-005).

## Decision 4: Each repair is shown to matter, and each check to be as sharp as before

- **Decision**: Every claim of the spec about the two checks is tried once with a failure brought about on purpose; everything changed for a run is taken back.
- **Result on the Mac, 2026-12-24:**

  | What was done | Check | Result |
  | --- | --- | --- |
  | The turn of the test sleeps 1 s before it writes; the test as it was | the unit test | failed: `left: 0, right: 256` — the failure of issue #6 |
  | The same turn; the repaired test | the unit test | passed, in 1.7 s |
  | A turn that writes nothing; the repaired test | the unit test | failed after 10 s: `no line came from the turn` |
  | The limit of waiting lines doubled in `start_turn` | the unit test | failed: `left: 512, right: 256` |
  | The readers of a turn do not wait for the screen | the unit test | failed: `left: 1001, right: 256` |
  | The further line held back 400 ms; the test before the review's finding | the unit test | failed: `left: 0, right: 1` |
  | The same; the test after it | the unit test | passed |
  | Two places freed for one line shown; the test after it | the unit test | failed: `left: 1, right: 0` |
  | The number written half a second late; the Given as it was | *a tool that prints without end* | failed: `too few processes were recorded` — the failure of F3 |
  | The same; the repaired Given | *a tool that prints without end* | passed |
  | The number never written | *a tool that prints without end* | failed in the Given: `waited 10s for: the number of the process that prints` |
  | The process in a session of its own and without a parent, where trellis cannot find it | *a tool that prints without end* | failed in the Then: `waited 5s for: every process to be gone` |

## What is not known

- What made the start of a process slow on the Mac on the evening of 2026-12-24, in bursts of minutes. Not the load of the processors alone, and not a build beside it: neither brought a start over 300 ms.
- Whether the same tail exists on Linux was not measured in this round's own work. The reviewing session measured it on the Linux workstation (the unit test alone, 40 runs each): 7 ms as a rule and 11 ms at most when quiet; 11 ms as a rule and 73 ms at most under 12 busy loops on 4 processors. A tail under load, far from 300 ms.
- Other waits that are short for the same reason: the review found one more in the same unit test, for the further line after one was shown; it is repaired (Decision 2). `src/` has no other after that. The steps of the features wait 10 s for most things, 5 s for the end of the terminal and in two steps of the conversation, and 2 s in one shared step; none waits a fraction of a second for something to arrive.
- The operator accepted the first point, 2026-12-24: the round closes issue #6 with the cause of the slow starts not found (`spec.md`, FR-007).
