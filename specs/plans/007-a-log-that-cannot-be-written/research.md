# Technical Research: A job's log that cannot be written

Measured on 2026-12-25 on the Linux workstation (Linux 6.12, x86_64, 4 processors) and on the Mac (macOS 27.2.1, arm64), `rustc` 1.100.1 on both. "Before" is `main` at `ea0bff6`; "after" is the repair of this round, tried in a copy before it was written into the branch. trellis ran in a pseudo-terminal with a stand-in for `tellme`, and the jobs were started with `trellis bg`. No statement here is about `tellme`.

The three mandatory questions of this skill (ends, BDD runner, test strategy) were decided in round 001 and stand. No gap was put to the operator, who had asked for the round to run without stopping.

*The copying process* is what round 006 made: `trellis copy-output <log>`, started once for every job, which copies the job's output out of a pipe into the log.

## Decision 1: What is wrong, seen again, on both systems

- **Decision**: All of it is repaired in one round: the repairs share four functions and depend on each other.
- **What was seen**, the same on Linux and on macOS in every row:

  | What happens | Before | After |
  | --- | --- | --- |
  | A mark of an earlier start is there, and a job prints one line | the report has the line and says `output incomplete` | the line, nothing else |
  | The log may not grow beyond 20,000 bytes | `output incomplete`, with the reason | the same |
  | The same, and no new file can be made beside the log | **`exit code 0`, `20000 bytes`, no word of missing output** | `output incomplete`, with the reason |
  | The same, and the report waits for the next start; or trellis is closed or killed while the job is running | no word of missing output | `output incomplete`, with the reason |
  | The copying stands still while the job prints its last output, leaves a `sleep 25` behind and ends; then it goes on, and the log is full | the report comes after 25.1 s | after 0.4 s |
  | The copying stands still for good | no report in 45 s | after 10.1 s, with `output incomplete` |
  | The copying is killed; the job prints 10 lines | `exit code 0`, the lines are missing, no word of it | `output incomplete`, with the reason |
  | The copying is killed; the job prints 589 KB | **the job stands still for ever**: no report in 20 s, the job still there | the job ends, `output incomplete` |
  | Nothing is wrong, 8 jobs one after another | report 0.05 to 0.13 s after the end | the same |
  | Nothing is wrong, and a process is left behind | 0.05 to 0.13 s | 0.14 to 0.25 s, see Decision 4 |

- **The mark after a start that failed**, on Linux, with four trellises side by side and 300 such starts in each: 7 marks, and 8 when it was counted again; after the repair 0. With one trellis alone it was 0 in 600 also before. So it needs a busy machine, and a job that comes next.
- **New in this list** is the killed copying. It follows from the end of that process being noticed by nobody, which issue #13 names; that a job stands still for it was not known. trellis itself holds the reading end of the job's pipe, to ask how much is in it, so the job gets no error from a pipe that nobody empties.
- **Alternatives considered**:
  - Three rounds, one for each finding: the waiting of F7 can only be right when what F8 is about is told, and both change the same lines.

## Decision 2: A log that is gone leaves no mark, and a new log starts without one

- **Decision**: When the copying process finds no log to open, it leaves no mark. And when trellis makes the log of a new job, it takes away a mark that is still there.
- **Rationale**: trellis makes the log before it starts the copying, so a log that is not there has been taken away, and trellis does that itself when the job could not be started. That is not a log that cannot be written. With this, a start that failed can leave no mark, whichever process comes first: either the log is still there and is opened, or it is gone.
- The second half is for the marks that are already there — a trellis of round 006 may have left one — and for a workspace whose kept state was removed, where the numbers begin again beside old files. When an old mark cannot be removed, the job is refused, as when its log cannot be made.
- **Alternatives considered**:
  - On a failed start, close the writing ends and wait for the copying process to end before the error is returned: proposed by the review of round 006. It works, but the loop of trellis would wait for another process there, and that wait needs a limit of its own.
  - trellis opens the log and hands the open file over as the standard output of the copying process: proposed in issue #13 as the best one. **It would lose output on macOS.** There a running trellis starts the program that was installed over it (round 006, Decision 7), and a trellis of round 006 gives it no standard output: all that a job writes would go nowhere. See Decision 7.
  - Only the second half: a copying process that comes late enough could still leave its mark after the next log was made.

## Decision 3: The copying process says at once that something is lost

- **Decision**: As soon as something cannot be written, the copying process writes the reason to its standard error, and trellis listens there. It leaves its mark as before. It begins that line with `lost: `, and only such a line counts while it runs. When it ends badly without having said it, how it ended is the reason, with the first other words there were: those about a panic, or the last words of an older version (Decision 7).
- **Rationale**: the mark needs room on the disk that has just refused to take the output. Words between two processes need none. And they come while the copying process still runs, which it does for as long as a process that the job left behind keeps the output open.
- The mark stays for a trellis that comes later: after the running one has ended or was killed, nobody listens. What is written then fails, and that is ignored; the job goes on and so does the copying.
- **Alternatives considered**:
  - Only the exit status, as the review of round 006 proposed: it comes too late when a process is left behind, and it has no reason in it.
  - trellis looks for the mark while it waits: no answer when no mark could be made.
  - Any words count: built first, green, and wrong. The system can write a warning at the start of every program. With one such on Linux (a library named in `LD_PRELOAD` that is not there) 30 of 30 whole outputs were called incomplete. An independent reading of the code before the pull request found it.

## Decision 4: When the end of a job is told

- **Decision**: After the job's process has ended, trellis waits for the first of these:
  1. the copying process says that something is lost — the report says so;
  2. the copying process ends — then it has written everything, or it was 1;
  3. a tenth of a second has passed, somebody else can still write into the pipe, and the log has the size it should have: what it held at the job's end and what was still in the pipe — as far as can be known, everything of the job is there;
  4. 10 seconds have passed — the report says that the last of the output was not there. When the copying process ends well after that and the report has not been made yet, nothing is missing any more, and that is what is then kept.
- **Rationale**: before, only the size of the log and the end of the copying process counted, and with a log that cannot grow and a process left behind neither ever comes. The end of the copying process is the better answer whenever it comes, and as a rule it comes within milliseconds: nobody can write into the pipe any more. The size is an estimate, made from two measurements 5 ms apart (round 006, Decision 4), and is now asked only when somebody else still holds the pipe. The system says whether that is so. That is the tenth of a second such a report comes later than before.
- **What this repairs besides**: output that the copying process has taken out of the pipe and not yet written is in neither place. Round 006 found that such output can be missing from a report on macOS, and that no check could hold it (its Decision 4). When nobody else can write, trellis now waits for the end of the copying, and the scenario *the copying is slow* holds it on macOS. On Linux it passes with this repair and without it. When something is left behind, the size stays an estimate: a write that takes longer than a tenth of a second can still be missed.
- **The 10 seconds** are for what cannot be foreseen: a copying process that was stopped from outside, or that is very slow. What is on its way when a job ends is at most what a pipe holds, 64 KiB as a rule. The number is this round's choice.
- **Alternatives considered**:
  - No limit: a report that never comes is the worst of the three things a report can do. The agent waits for it and does not know.
  - Only a limit, and nothing told: every job with a full log and a process left behind would be reported 10 seconds late.

## Decision 5: When the copying ends early, trellis reads on

- **Decision**: When the copying process ends badly, trellis reads the rest of the job's output and drops it.
- **Rationale**: round 006 says of a log that cannot be written that the job must not be held up or ended by it (FR-007 there). A dead copying process is another way to the same place. What was lost is told by the report.
- It reads through the end of the pipe it holds already. Listening costs one more open file for every running job, two instead of one, and two for a job that has ended for as long as what it left behind runs; a terminal of macOS allows 256.
- The copying process does not end when it is asked to (signals 1, 2 and 15), as at a logout, when everything gets that at once: it ends by itself when nobody can write any more, and until then it has the last words of the job to copy.
- **Alternatives considered**:
  - trellis lets go of the pipe: the job is then ended by the system at its next write, although nothing is wrong with it.
  - trellis goes on with the copying itself: it would then write into the file that may just have been the reason. A file that may not grow is told to a process by a signal, and that signal ends trellis.

## Decision 6: That output is missing is kept with the job

- **Decision**: The reason is a field of the job in the kept state, written as soon as trellis is told, also while the job runs. The report is made from it, or else from the mark.
- **Rationale**: a report can be made after the next start, because it had to wait or because the job was cut off, and then nobody is there who was told. Without the field it would depend on the mark alone, which is what Decision 3 is there to avoid.
- The first form of this round handed the reason over at the end of the job. It was green, and wrong for a job that is cut off: the reason was then in nobody's hands.
- An ending trellis listens for up to half a second after its jobs have ended, and keeps what it is told then: what a job wrote last may not have found room.
- An older trellis that reads such a state ignores the field.
- **Alternatives considered**:
  - Only in memory: loses it at the next start.

## Decision 7: `trellis copy-output <log>` keeps its meaning

- **Decision**: One argument, the log, which is opened by its name; everything from standard input goes to its end. The words on standard error are added and nothing is taken away. A comment in the program says that this meaning is not to be changed.
- **Rationale**: on macOS a running trellis starts the program that now has its name (round 006, Decision 7). So one version calls the copying of another whenever trellis is installed while a conversation is open. Measured with the program of `main` and the repaired one, each running with the other installed over it, on both systems: 28,904 bytes of a job were all in the log, in all four cases; and with a log that may not grow beyond 20,000 bytes, the report said `output incomplete` in all four. On macOS, with the program of `main` installed over the repaired one, the reason was a line that only the program of `main` writes: it was indeed the other one that copied.
- **Alternatives considered**:
  - A new word for a new meaning, beside the old one: two ways to do one thing, one of them only for programs of the past.

## Decision 8: How a log that cannot be written is brought about in the checks

- **Decision**: The helper of the stand-ins (round 002) gets one more thing to do: it starts a program under a limit on the size of files. The scenarios start trellis through it.
- **Rationale**: everything trellis starts inherits the limit, so the copying process meets it in the log, as a full disk would be met. All else that is written in such a scenario is smaller. Round 006 had only unit tests for this, because no such limit had been tried on macOS. It behaves the same there: under a limit of 8,192 bytes, three pieces of 5,000 bytes give 5,000, 3,192 and `File too large`, error 27, on both.
- **The copying that stands still** can be a check on both systems too, against what round 006 found (its Decision 4). There a process stopped in a read had taken the only line out of the pipe. With 12,000 bytes in lines of 20 it took 40 bytes on macOS and none on Linux; the rest waited in the pipe.
- "No new file can be made beside the log" is a folder without the right to write into it. A test run as `root` would not be stopped by that, and the scenario would then pass for another reason.
- **Alternatives considered**:
  - A small disk of its own, really full: needs rights a test does not have.
  - A folder in the place of the mark: the report looks there too, so it would say something for the wrong reason.

## Decision 9: Each repair is shown to matter

- **Decision**: Every repair of this round was taken away once, alone, and the checks were run: the 27 scenarios of `reporting-a-job.feature` and the unit tests of the files that changed. On the Mac, 2026-12-25. Each of the 20 made a check fail.

  | Taken away | Scenarios that failed | Unit tests that failed |
  | --- | --- | --- |
  | a new log starts without an old mark | *a start that failed had left its mark* | 1 |
  | a log that is gone leaves no mark | — | 1 |
  | the words of the copying process are heard | 3 | 1 |
  | only its own words count | — | 2 |
  | lost output ends the waiting | *a process left behind still holds the output open*; *a job that starts a server while the disk is full* | 2 |
  | the waiting has a limit | — | 1 |
  | the limit is a reason for missing output | — | 1 |
  | the size of the log counts, not only the end of the copying | *somebody killed the job* | 1 |
  | it counts only after a tenth of a second | — | 1 |
  | it counts only while somebody can still write | *the copying is slow* — on macOS only, see Decision 4 | — |
  | the pipe is read on when the copying ends badly | *nobody copies the output any more*; *a job that prints more than a pipe holds* | — |
  | a bad end is told | *nobody copies the output any more* | 1 |
  | a good end is told | — | 1 |
  | the copying goes on when it is asked to end | *everything is asked to end* | — |
  | an ending trellis listens | *the last words of a job that was cut off* | — |
  | the reason is kept with the job | *trellis was killed while the job was running*; *the last words of a job that was cut off* | 1 |
  | it is kept at once | *trellis was killed while the job was running* | — |
  | the report is made from what is kept | 4 | 1 |
  | the report looks for the mark too | — | 2 |
  | no empty brackets | — | 1 |

- **By hand**, with the program as it was committed, on both systems: every row of the table in Decision 1; a job cut off by closing trellis, and by killing it, with no mark; and a copying process that stood still for longer than the limit and then went on before the report was made: the report said nothing of missing output, and the log was whole. 1,200 starts that failed left 0 marks (Linux).

## What is not known

- A copying process that stands still for longer than the limit and then goes on, *while a process left behind keeps it running*: it does not end, so nobody takes back that the last of the output was not there in time, although it came later. The report then says something that was true when the job was reported and is not any more.
- A disk that is really full, and a disk on the network that does not answer: neither was tried. The limit on the size of files and the stopped process stand in for them.
- Whether anything but a person ends the copying process early in practice. It is small, and it was only ever killed on purpose.
