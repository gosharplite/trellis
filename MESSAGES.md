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
| F2 | A unit test of round 001 fails in bursts on the Mac — 7 of 13 runs of the gate on `main`: `a_turn_that_writes_without_end_waits_for_the_screen` | closed in S12 | S10, below; [issue #6](https://github.com/gosharplite/trellis/issues/6) |
| F3 | The scenario *a tool that prints without end* failed once on the Mac: its last step found 2 recorded processes where it asks for 3 | closed in S12 | S11, below |
| F4 | A unit test fails now and then when the test program is run by itself, not through cargo: `a_job_number_is_not_used_again_after_a_new_start` | open | S14, below |

## S10 · 2026-12-24

### F2 · A unit test that fails in bursts on the Mac

`process::tests::a_turn_that_writes_without_end_waits_for_the_screen` (`src/process.rs`) fails now and then on the Mac
since the merge of round 002: it counts 0 lines of a started turn where it expects 256. Always this test, always 0.

- **How often, on `main` on the Mac, 2026-12-24:** of 13 runs of the whole gate (`make check`), 7 were red and 6 green.
  The red ones came in bursts: the first run after the pull; one run during the closeout; then 5 of 6 runs one after
  another; then 3 green runs in a row. In between, the unit tests run without the rest of the gate passed every time:
  the test alone 50 times, all unit tests 16 times, `cargo test --locked` 4 times, `make test` 4 times, and three other
  orders of the gate's parts 4 times each.
- **Before the merge** the gate passed on the round's branch in every run of the day, about twelve.
- **Reading, not proven:** the test waits at most 300 ms for the first line of a turn it has just started. Measured
  outside the test on a quiet Mac, a script written a moment before gives its first line after about 30 ms. Something
  on the machine makes a start slow for a while; what, is not found. The load was about 8 at the first failure and
  about 2.5 during the burst.
- **Not from round 002:** that round changed no file under `src/`, and the failing test is of round 001.
- **Reproduction:** `for i in 1 2 3 4 5 6; do make check; done` — not reliable: 5 red of 6 once, 0 red of 3 right after.
- **Suggested:** a longer wait for the first line only, in a round (the test belongs to the product's code). Named in
  the row of T3. Until then a red gate on the Mac that shows only this test is run again before it is believed.
- Status: `open`.
- Added after S10's closeout: [issue #6](https://github.com/gosharplite/trellis/issues/6) holds the finding in detail, with 12 more runs that did not bring the
  failure back.
- **Closed in S12** by round 003 ([pull request #7](https://github.com/gosharplite/trellis/pull/7)): the test waits up to 10 s
  for a line to arrive and 300 ms only for a silence. The failure was brought about on purpose and repaired. What made a
  start slow on the Mac that evening was **not found**; the operator accepted closing issue #6 with that open
  (*"Yes, accept closing issue #6"*, recorded in a comment on the pull request). A failure with
  `no line came from the turn` would be a new finding.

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
