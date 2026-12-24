# Technical Research: `make check` passes on macOS

Everything below was measured on 2026-12-24 on the Mac (macOS 27.2.1, arm64; `rustc` 1.100.1), on the commit `b376078`, where `make check` ended with exit code 2: 72 scenarios, 68 passed, 4 failed, the same four in five runs. No statement here is about `tellme`: the checks use its stand-in.

The three mandatory questions of this skill (ends, BDD runner, test strategy) were decided in round 001 and stand: one end, `cli`; `cucumber` (Rust); end to end through a pseudo-terminal with a stand-in for `tellme`. The operator asked for the round to run without stopping; no gap of this research changes a requirement, so `/axb-clarify` was not entered.

## Decision 1: All four failures are faults of the checks, none of trellis

- **Decision**: No file under `src/` changes. The four checks are repaired in the test steps and in the two stand-ins.
- **Rationale**: For each failure the cause was found and proven by a run:

  | Scenario | Cause | The run that shows it |
  | --- | --- | --- |
  | *the agent forgot a helper* (`showing-a-turn.feature`) | The step starts the process with the command `setsid`. macOS has none: `command -v setsid` prints nothing. The shell fails to start the process, and the number it writes down belongs to nothing. | The step's message: `the process left behind is gone`. |
  | *a thousand lines* (`reporting-a-job.feature`) | The job stand-in starts two helper processes and ends them. The `bash` of macOS (3.2) writes a line for each to standard error, which is the job's output file. | The stand-in run alone with the script of the scenario: under `bash` 5.2, 1000 lines; under `/bin/bash` 3.2, 1002 — the two more are `… Terminated: 15 sleep 60`. |
  | *a prepared shed* (`starting-a-job.feature`) | The step expects the resolved path of the folder; the job prints the unresolved one. On macOS the temporary folder is behind a symbolic link (`pwd` begins with `/var`, `pwd -P` with `/private/var`). | The step's message names a path that begins with `/private/var`. |
  | *trellis was killed in the moment it started the job* (`starting-again.feature`) | When trellis is gone, the stand-in for `tellme` cannot write its reply. `bash` 3.2 keeps the unwritten text and puts it into the next thing it writes — the record of turns. | The record read at the failure: `start 1`, `reply to: start the job`, `end 1`. The harness expects a number after the first word of each line. |

  In every case trellis did what the scenario asks.
- **Alternatives considered**:
  - Changing trellis so that the checks pass: nothing in trellis is wrong, and a change would be without a requirement.

## Decision 2: The harness runs the stand-ins with the shell the system brings

- **Decision**: The stand-ins stay `bash` scripts and must run under `bash` 3.2 as well as 5. They are found through the fixed search path the harness gives to trellis (`/usr/local/bin:/usr/bin:/bin` after the stand-in's own folder), which on macOS leads to `/bin/bash` 3.2.
- **Rationale**: It needs no tool beyond what the README names (NFR-001). The fixed search path is what keeps an installed `trellis` or `tellme` of the machine out of the checks; widening it for a newer `bash` would weaken that.
- **Alternatives considered**:
  - Requiring a `bash` 4 or newer on macOS (Homebrew): one more tool to install, and the search path would have to name where it is.
  - Rewriting the stand-ins in Rust: the largest change, for scripts that are 25 and 60 lines and readable beside the steps.

## Decision 3: What the shells cannot do alike, the test program does

- **Decision**: The test program `bdd` is also the helper of the stand-ins. Called as `$STANDIN_HELPER standin detach <program> …` it moves into a session of its own and becomes that program; called as `$STANDIN_HELPER standin now` it prints the time in microseconds. Called in any other way it runs the features. The harness puts its own path into `STANDIN_HELPER`.
- **Rationale**: It is built by the same `cargo test` on every system, with `rustix`, which the tests already use. Becoming the program keeps the process number the shell wrote down, as `setsid` does on Linux.
- **Alternatives considered**:
  - `perl -MPOSIX -e 'setsid(); exec @ARGV'`: both systems have `perl` today, but it is a tool nobody named, and the maker of macOS has said that its scripting languages may leave the system.
  - `python3`: on macOS a stub of the Command Line Tools; not on every Linux.
  - `setsid` from Homebrew: one more tool to install.

## Decision 4: The record of turns is written by a program of its own

- **Decision**: The stand-in for `tellme` writes the line `end <n>` with the program `printf` (through `env`), not with the shell's own `echo`.
- **Rationale**: A program of its own has nothing of the shell's unwritten text. Proven: with the shell's `echo` the scenario fails as in Decision 1; with the program it passes.
- **Alternatives considered**:
  - Sending the reply somewhere harmless first: it depends on how one version of one shell handles its buffer.

## Decision 5: The job stand-in gives its helper processes up before it ends them

- **Decision**: After starting its two helper processes the job stand-in runs `disown -a`.
- **Rationale**: The shell then writes nothing about them, in 3.2 and in 5. Proven: 1000 lines with it, 1002 without, under `bash` 3.2.
- **Alternatives considered**:
  - Sending the shell's messages to `/dev/null` around the `kill`: the message is written later, when the shell notices the end, not by the `kill` line.

## Decision 6: A folder is compared by its resolved path on both sides

- **Decision**: The job of the scenario prints `pwd -P`; the step goes on comparing with the resolved path of the folder.
- **Rationale**: Both sides then name the folder itself, however it was reached. On Linux nothing changes: its temporary folder is not behind a link.
- **Alternatives considered**:
  - Comparing the unresolved paths: it would pass on both systems today, but it compares how the path was written, not where the job ran.

## Decision 7: A time that was not measured fails the check

- **Decision**: The stand-in for `tellme` takes the time from the shell where the shell knows it (`EPOCHREALTIME`, `bash` 5) and from the helper of Decision 3 otherwise. The step of the scenario *a job that runs long* fails with `the time was not measured` when the time is 0.
- **Rationale**: `bash` 3.2 does not know `EPOCHREALTIME`. The stand-in then wrote 0, and "in under 1 second" passed without a measurement — on macOS the check of round 001's NFR-001 proved nothing. Proven: with the helper's time replaced by `0`, the step fails with that message.
- **Alternatives considered**:
  - The helper's time on both systems: one way instead of two, but it changes what Linux measures for no gain there.
  - Measuring in the harness: it would add the harness's own waiting, up to 15 ms a look, to the time of `trellis bg`.

## Decision 8: Each repair is shown to matter

- **Decision**: Each of the five repairs (Decisions 3 to 7) is taken away once, alone, and its scenario is run: it must fail.
- **Rationale**: A repair that changes nothing would hide an unknown cause. Result on the Mac, 2026-12-24:

  | Repair taken away | Scenario | Result |
  | --- | --- | --- |
  | the helper's `detach` (back to `setsid`) | the agent forgot a helper | failed: `the process left behind is gone` |
  | `disown -a` | a thousand lines | failed: 1002 lines |
  | `pwd -P` | a prepared shed | failed: waited 10 s for the resolved path |
  | the program that writes `end <n>` | trellis was killed in the moment it started the job | failed: a line of the record without a number |
  | the helper's `now` | a job that runs long | failed: `the time was not measured` |

  A sixth run was added after the reviews of the pull request. Until then the first row showed only that a missing command starts no process; nothing showed the session. With `setsid()` taken out of the helper, and the step waiting for the session: *the agent forgot a helper* failed with `waited 5s for: a session of its own`.

## What is not known

- Other versions of macOS, and a Mac with an Intel processor: not measured.
- The gate on Linux was not run by the session that did the round. The reviewing session ran it on the Linux workstation; see `tasks.md`, T014.
- A Mac with a `bash` in `/usr/local/bin` (where Homebrew puts one on an Intel Mac): the stand-ins would run under that shell, and the gate there would not exercise what this round repairs.
