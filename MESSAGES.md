# trellis — Messages

The running log of this repository: the operator's rulings and clarifications, notes that do not warrant a plan,
**parked findings** (things a session noticed but was not asked to fix) and **SOP feedback** (a defect in the SOP
found by following it). Append-only; the public-records rule of [README.md](README.md) applies to every entry.

- A finding is numbered `F<n>` and carries the command that produced it and a status: `open` · `closed in S<n>` ·
  `accepted in S<n>` (known, by design, not to be fixed — it takes the operator's ruling, quoted in the entry).
- A closed finding is annotated, never deleted. An open or accepted finding never leaves the index.
- Retention: this file keeps the index and the sections of the three most recent sessions that wrote to it; older
  sections move, verbatim, to `docs/archives/messages/<YYYY-MM>.md`.

## Findings index

| # | Finding | Status | Body |
|:---|:---|:---|:---|
| F1 | SOP feedback — host profile files keyed by host name cannot be kept in a public repository | open | S1, in [docs/archives/messages/2026-12.md](docs/archives/messages/2026-12.md) |
| F2 | A unit test of round 001 fails in bursts on the Mac — 7 of 13 runs of the gate on `main`: `a_turn_that_writes_without_end_waits_for_the_screen` | closed in S12 | S10, in [docs/archives/messages/2026-12.md](docs/archives/messages/2026-12.md); [issue #6](https://github.com/gosharplite/trellis/issues/6) |
| F3 | The scenario *a tool that prints without end* failed once on the Mac: its last step found 2 recorded processes where it asks for 3 | closed in S12 | S11, below |
| F4 | A unit test fails now and then when the test program is run by itself, not through cargo: `a_job_number_is_not_used_again_after_a_new_start` | open | S14, below |
| F5 | On Linux the scenario *a terminal that reads slowly all the time* passes also without the repair it was written for | open | S15, below |
| F6 | A job that could not be started can leave a mark that says the next job's output is incomplete | open | S15, below |
| F7 | A log that cannot be written, together with a process a job left behind, can hold the job's report back | open | S15, below |
| F8 | The reason in `output incomplete: … (…)` can be empty | open | S15, below |

## S11 · 2026-12-24

### F3 · A scenario that failed once on the Mac, in a count of its own step

In the second of three runs of `make check` at the closeout of S11, on `main` at `d3d29d2`, one scenario failed:
*a tool that prints without end* (`specs/truth/features/cli/lifecycle/ending-trellis.feature`, the step at line 27,
`Then within 5 seconds nothing that trellis started is still running`). Its message: `too few processes were recorded`,
with 2 process numbers.

- **How often:** once. Not seen in about 35 earlier runs of the features on the Mac that day, nor in the run before and
  the run after it. The unit test of finding F2 passed in all three runs.
- **What the step does:** before it waits for the processes to be gone, it reads the process numbers the scenario
  wrote down (the terminal's, each run's, and what a run left behind) and asks for at least 3. It reads them once.
- **Reading, not proven:** the Given of the scenario lets the stand-in start `yes … &` and then write that process's
  number into a file. The Given ends as soon as the screen shows the output. `yes` can be on the screen before the
  shell has written the number, and the terminal may be closed in between. Then the file is missing when the Then
  reads it: 2 numbers, not 3. That would be a fault of the step, which does not wait for what it counts, and not of
  trellis.
- **Reproduction:** none; `make check` three times gave it once.
- **Not examined:** whether Linux can show it too. Nothing in the reading is special to macOS.
- **Suggested:** the Given waits until the number is written. In a round: the steps belong to the tests of the
  product. Named in the row of T3.
- Status: `open`.
- **Closed in S12** by round 003 ([pull request #7](https://github.com/gosharplite/trellis/pull/7)): the reading was proven —
  with the number written half a second late the old step failed with the same message — and the Given now waits until
  the number is written down. The reviewing session brought the same failure about on Linux: it was not special to
  macOS.

## S14 · 2026-12-24

### F4 · A unit test that fails when the test program is run by itself

`state::tests::a_job_number_is_not_used_again_after_a_new_start` (`src/state.rs`) fails now and then with
`this workspace is already open in another trellis`, when the unit tests run in parallel. Found by the reviewing
session on the Linux workstation, in its two reviews of pull request #10; not seen by the session on the Mac.

- **How often, on Linux, the test program started by itself:** on `main` before round 004, 6 of 73 runs; on the branch
  of round 004 at its last commit, 5 of 134 runs. With one test thread: 0 of 25.
- **Not through the gate.** `make check` starts the tests through cargo, and `.cargo/config.toml` lets them run one at a
  time there, for this very reason (round 001). Through cargo the review saw 12 of 12 runs green on Linux. So this
  finding does not make the gate red.
- **Reading, the review's, not proven:** another test forks a process while this test holds the lock file of a
  workspace; the child keeps the lock open for a moment after the test has let it go, and the next start in the test is
  refused. The same kind of cause as `Text file busy`, which round 004 repaired for the tests of `src/process.rs` by
  starting scripts that are files of the repository. This test holds a lock, not a script, and needs another repair.
- **Reproduction:** on Linux, the unit-test program of the crate started by itself, many times.
- **Suggested:** in a round, when one touches `src/state.rs` or its tests. Until then: run the unit tests through cargo.
- Status: `open`.

## S15 · 2026-12-24

Four findings of the reviewing session on the Linux workstation, from its second reviews of pull requests #11 and #12.
Both came a minute before the merge and were not acted on. None was seen by the session on the Mac.

### F5 · A scenario that does not notice its fault on Linux

*A terminal that reads slowly all the time* (`specs/truth/features/cli/conversation/showing-a-turn.feature`: 600 lines of
90 characters, 6,000 bytes a second) was written for the repair that lets the limit for what a turn left behind begin
after the turn's own output. On the Mac it fails without that repair (`436 of 600 lines`). **On Linux it passes without
it.** There only the unit test `a_turn_whose_lines_are_taken_slowly_is_not_ended_before_its_last_line` holds the repair.

- **Reading, the review's, not measured:** at that pace a Linux terminal takes its bytes in bursts with more than half a
  second between them, and the older form of the repair did not count such gaps.
- **What does fail on Linux without the repair, tried there:** short lines (`reply line 00001` as the whole line),
  5,000 of them, at 40,000 bytes a second — `4,278 of 5,000`. Whether these numbers also fail on macOS without the
  repair has to be tried there.
- **Suggested:** other numbers for that example, in a round: it is a feature file of truth.
- Status: `open`.

### F6 · A failed start can leave a false mark for the next job

`trellis bg no-such-program` starts the process that copies the output first, and then fails to start the job. trellis
removes the log; if the copying process only then comes to open it, the file is gone and it writes `<log>.incomplete`.

- **How often:** the mark was seen after 1 of 150 failed starts, on Linux.
- **What follows, from reading and not seen:** the next job gets the same number, and `create_log` does not remove an
  old mark. Its report would say `output incomplete` although its log is whole — a wrong statement in a report.
- **Suggested, by the review:** when the job cannot be started, close the writing ends and wait for the copying process
  to end before the error is returned; its pipe is at its end, so that is milliseconds. Removing the mark in
  `create_log` alone would leave a gap for a late copying process.
- Status: `open`. The one to take first.

### F7 · A full log and a process left behind can hold a report back

The end of a job is told when its log has reached the size that was owed, or the copying process has ended. If the last
output could not be written, the log never gets there; and if the job left a process behind that keeps the output open,
the copying process does not end either. The report then comes only when that process ends.

- **How sure:** with the copying process stopped for a moment to force the timing, the report came after 25.2 s, the
  lifetime of a `sleep 25` left behind. Without forcing it, 40 of 40 such jobs were reported at once.
- **Suggested, by the review:** let the waiting also end when the mark `<log>.incomplete` exists.
- Status: `open`.

### F8 · The reason of an incomplete output can be empty

When the mark can be created but nothing can be written into it, the report says
`output incomplete: not all of it could be written to the output file ()`. Brought about on Linux with the copying
process limited to files of 0 bytes; a disk that is really full was not tried.

- **Suggested, by the review:** leave the brackets out when the reason is empty. When not even an empty file can be
  created, nobody is told; passing on the exit status of the copying process would cover that when nothing was left
  behind.
- Status: `open`.
