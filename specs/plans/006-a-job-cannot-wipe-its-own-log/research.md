# Technical Research: A job cannot wipe its own log

Everything below was measured on 2026-12-24 on the Mac (macOS 27.2.1, arm64; `rustc` 1.100.1), on `main` at `2cca0b3` — the program as it was before this round — and on this round's branch. No statement here is about `tellme`: a job is started by trellis, and the checks use the stand-ins.

The three mandatory questions of this skill (ends, BDD runner, test strategy) were decided in round 001 and stand. One gap of this research would have changed existing behaviour that the operator had accepted; it was put to the operator (Decision 3).

## Decision 1: The failure, and where it can be seen

- **Decision**: The log of a job is no longer the job's standard output and standard error. The job gets a pipe.
- **The failure**, as the review of round 001 saw it on Linux: `echo first line; echo second line; echo oops > /dev/stderr; echo last line` left `oops`, 18 bytes of nothing and `last line` in the log. `> /dev/stderr` opens what the standard error is, again, by its name, and empties it — and it was the log.
- **Seen again on today's program, on the Mac:**

  | What the job does between its lines | Lines in the report and in the log |
  | --- | --- |
  | `echo oops > /dev/stderr` | all four — **the failure does not show on macOS** |
  | `echo oops > /dev/stdout` | all four |
  | `echo oops \| tee /dev/stderr >/dev/null` | all four |
  | cuts its standard output to nothing (the system call that `>` makes on Linux, made directly) | **only `last line`**: the two lines before are gone |

  On macOS `/dev/stderr` hands back the open file as it is and does not empty it; on Linux it opens the file anew. So the three natural forms fail on Linux only. The fourth does on both systems what `>` does on Linux, and is the one that was seen red on the Mac.
- **Rationale**: a file can be emptied and cut by whoever has it open for writing; a pipe cannot. Opening a pipe again by its name gives the same pipe.
- **Alternatives considered**:
  - Opening the log so that every write goes to its end: the review tried it. It removes the bytes of nothing, not the loss.
  - A file that can only grow, by a mark of the file system: needs rights trellis does not have on Linux.

## Decision 2: A process of its own copies the pipe into the log

- **Decision**: For every job trellis starts itself once more, as `trellis copy-output <log>`, with the reading end of the pipe as its standard input. That process writes everything it reads to the end of the log and ends when nothing can write into the pipe any more. It has a session of its own and is not among what trellis ends.
- **Rationale**: see Decision 3 for why it is a process and not a thread. It is trellis itself and no other program, so that nothing new has to be on the machine. In a session of its own it does not get what the terminal sends to the session of trellis.
- It never stops reading, also when the log cannot be written: a job must not be held up by a full disk. What could not be written is lost, as before.
- A job that writes faster than it is copied is held back by the pipe; nothing of it is kept in memory beyond one buffer.
- **Alternatives considered**:
  - `cat >> log`: a program that has to be found on the machine, for eight lines of code.

## Decision 3: The copying outlives a trellis that is killed — the operator's decision

- **Decision**: by the operator, asked on 2026-12-24: *"Separate copier"*. A job goes on when trellis is killed, and what it writes afterwards reaches its log.
- **What was measured before the question**, with trellis killed by signal 9 while a job ran, and the job then printing a line, waiting a second, printing another:

  | How the output is copied | The job afterwards | The log |
  | --- | --- | --- |
  | not at all: the job writes the file itself (before this round) | went on to its end | both lines |
  | by a thread of trellis (built first in this round) | **ended by the system at its first write**: the pipe had no reader any more | **empty** |
  | by a process of its own (this decision) | went on to its end | both lines; the copying process gone afterwards |

- **Rationale**: ADR 0001, accepted by the operator, says that a trellis which is killed ends nothing, and the next start tells the agent that the job may still be running and where its output is. The thread would have made that untrue for every job that writes.
- **Alternatives considered**:
  - The thread, with ADR 0001 and the README changed to say that a job ends at its next write after a kill: simpler, and it was built and green. Not chosen.

## Decision 4: The end of a job is told when its output is in the log

- **Decision**: When a job's process has ended, trellis asks how much the job has written — what the log holds and what is still in the pipe, asked twice a moment apart — and tells the end of the job when the log holds that much, or the copying process has ended.
- **Rationale**: the report is made from the log. Before, the job had written the file itself by the time it ended; now the last of it is on its way for a moment.
- **Pinned on Linux, by hand, by the review of the pull request**: with the copying process stopped by a signal, a job that printed `hello` and ended was not reported for 3 seconds, and its report held `hello` once the copying went on; with the waiting taken out the report came at once and said `output: none`. So this is a repair and not only a precaution.
- **Not pinned by a check of the gate, and why**: the same experiment cannot hold on macOS. There a process that is stopped while it waits in a read still finishes that read first — measured: with the copying process stopped, the pipe held 0 bytes after the job had written, and the log held 0 too. What the stopped process has taken is in neither place, and trellis cannot see it. A scenario of this kind would therefore be red on the Mac for a reason of the system. Two other attempts did not pin it either: with the waiting taken out, the 16 scenarios of the reports passed 5 times of 5, and a job that writes five million bytes at once was reported with all of them 8 times of 8 — the copying is done before the report is made.
- **What follows for macOS**: a copying process that is stopped from outside at the wrong moment can make a report come before the last bytes are in the log. In ordinary running that moment is a few microseconds, and asking twice covers it.

## Decision 5: Each repair is shown to matter, where it can be

- **Result on the Mac, 2026-12-24.** Everything changed for a run was taken back.

  | What was done | Check | Result |
  | --- | --- | --- |
  | The job gets the file itself (the program before this round) | *a job that cuts its standard output to nothing* | failed: the report holds `["last line"]` |
  | The copying process ends when its parent is gone | *a job that goes on writing* | failed: the log holds the first line and not the second |
  | The copying process copies nothing | *a job that cuts its standard output to nothing*; *a job with last words* | failed: no output in the report; the job's first line never came |
  | The end of a job is told at once (Decision 4) | the 16 scenarios of `reporting-a-job.feature`, 5 times; a job that writes five million bytes at once, 8 times | **passed** — not pinned by the gate; pinned by hand on Linux, see Decision 4 |
  | The copying process stays in the session of trellis | *a job with last words*, 3 times | **passed** — not pinned |

- The last two rows are said as they are: two parts of the repair that no check of the gate holds. The spec makes no claim that rests on either alone.

## Decision 6: A job that cuts its own output, for the checks

- **Decision**: The helper of the stand-ins (round 002) gets one more thing to do, `empty-output`: it cuts whatever its standard output is to nothing, as `>` does to a file on Linux, and says by its exit status whether it could.
- **Rationale**: it makes the failure of the item visible on macOS too (Decision 1), so that the round has a check that was red on the machine it was done on.

## Decision 7: trellis starts the program that is running, not the file it was started from

- **Decision**: On Linux the copying process is started as `/proc/self/exe`, which is the running program whatever has happened to its file. Elsewhere it is started by the name the system gives for the running program.
- **Rationale**: found by the review on Linux. When a new trellis is installed over the old file while a conversation is open — the usual way to install is to rename a new file over the old — the old name no longer leads to a program there, and every `trellis bg` was refused with `the job's output cannot be kept: No such file or directory` until trellis was started again. Before this round trellis never started itself, so it had no such fault. The reviewer tried this repair there: the job runs and is reported.
- The trellis that is running then gets the copying process of its own version, so the two always fit.
- **On macOS** the name leads to the new file after such a replacement, and the new program is started. That works as long as `copy-output` means the same in it. Measured on the Mac: the scenario *a new version is installed while the conversation is open* passes with this repair and without it — **it can fail on Linux only.**

## Decision 8: A log that could not be written is marked, and the report says so

- **Decision**: When the copying process cannot open the log or cannot write to it, it goes on reading to the end, so that the job is neither held up nor ended, and writes a small file beside the log, `<log>.incomplete`, with the reason. The report then has one more line, before the output it repeats: `output incomplete: not all of it could be written to the output file (<reason>)`.
- **Rationale**: found by the review on Linux, with the size of files limited in place of a full disk. Before this round the job itself got the error and usually failed, so the agent saw `exit code 1`. With a pipe the job gets no error, and the report said `exit code 0` over a log that was cut — a loss without a sign, which is what this round is against.
- A file beside the log, and not a field of the kept state, because the copying process is not trellis and outlives it: the mark is there whoever reads the log, and whenever.
- A file that may not grow is told to a process by a signal that would end it; the copying process takes that signal, so that it becomes an error of the write like any other.
- **Also repaired on the way**: when the log could not even be opened, the copying process ended at once, and the job would then have been ended by its first write. It reads on now.
- **Not covered**: a log that stops being writable after the report was made, because a process the job left behind goes on writing. Nobody is told then.
- **Checked by unit tests, not by a scenario**: a scenario would need a log that cannot be written inside a running trellis. The copying is tried with an output file that is a folder; the report is tried with the mark in place.

## What is not known

- Linux: nothing of this round was run there by the session that did it. The reviewing session ran the first form there: the gate green; with the program of `main` exactly four scenarios red, the three that can fail only there among them.
- Decision 8 with a disk that is really full, or with a limit on the size of files, was not run by the session that did the round.
- Programs that behave differently when their output is a pipe and not a file. Neither is a terminal; none was looked for.
- A job that leaves behind a process which keeps the output open for a long time: the copying process stays as long. Not tried beyond the scenarios of round 001.
