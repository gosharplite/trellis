# ADR 0001 — How the first slice of trellis is built

- **Status**: Accepted
- **Date**: 2026-12-24
- **Deciders**: drafted by the agent of round 001; accepted by the operator on 2026-12-24
- **Supersedes**: —
- **Related**: [round 001](../../specs/plans/001-conversation-screen-and-reporting-job/research.md) ·
  [issue #1](https://github.com/gosharplite/trellis/issues/1) · `gosharplite/tellme` issue #216 ·
  *Decisions Locked* D7 to D16 in [STATUS.md](../../STATUS.md)

## Context

The operator asked for round 001 to run to its pull request without stopping. Its steps normally put questions to the
operator: three mandatory ones in the research step, and whatever issue #216 leaves open. The agent answered them
itself. This ADR names every such answer that the operator might have given differently, so that none of them passes as
the operator's decision.

## Decision

- **D1 — One end, tested through a real terminal.** trellis is one command-line program. Its Gherkin is run by the
  Rust crate `cucumber`, against the built program in a pseudo-terminal, with a stand-in for `tellme`.
- **D2 — A scrolling conversation.** Output is written into the terminal's normal screen; only a status line and the
  input line below it are redrawn. There is no full-screen interface.
- **D3 — A turn is `tellme -r -- <prompt>`.** Reply and progress are both shown as they arrive.
  - *Replaced on 2026-12-24 by round 004:* a turn is `tellme -r` with the prompt on its standard input, at most
    1,048,576 bytes ([`research.md` of that round](../../specs/plans/004-the-prompt-on-standard-input/research.md),
    Decisions 1 and 2). The second sentence stands.
- **D4 — `trellis bg`.** Several arguments are a program with its arguments; a single argument is a line for the
  shell, unless it is only a program's name. It reaches its trellis over a socket named in the environment of the turn.
- **D5 — The wake prompt.** Its first line is `[trellis] Report of job N - an automatic event, not user input.` The
  second says that the operator has not written it and consents to nothing by it. Output of up to 2,000 bytes is
  included, every line marked with `| `; longer output stays in its file.
- **D6 — After a restart, reports wait for the operator.** Jobs that were cut off, and reports that were still
  waiting, reach the agent only after a prompt of the operator has been answered.
- **D7 — After a restart, no prompt runs again.** The operator's waiting prompts, and whatever was running, are shown
  and dropped. The operator types again what is still wanted. **Decided by the operator on 2026-12-24:** this holds for
  a report too. When the terminal closes during its turn, the report is shown as cut off and not sent again ("不要再送一次").
  The same holds after a kill or a power cut; the operator accepted that with this record.
- **D8 — Leaving is Ctrl+D on an empty line**, asked twice while a turn or a job is running. Ctrl+C only clears the
  input line; there is no key that interrupts a turn.
- **D9 — The state is in the workspace**, in `.trellis/`, closed to other users.
- **D10 — A report whose turn failed comes again**, after the operator's next prompt has been answered. An agent that
  had read it before its turn failed gets it more than once, and a report whose turn fails every time comes back every
  time: there is no limit yet. A turn that was *cut off* is another case and follows D7: its report is
  not sent again, whether the terminal closed or trellis was killed.
- **D11 — Turns and jobs have no terminal.** Each runs in a session of its own. A command that asks for a password or
  another answer on the terminal fails, and its job reports that.
- **D12 — Two seconds to end.** When trellis ends, turns and jobs are asked to end and are killed after 2 seconds.

## Alternatives considered

- **Stopping at each question**: the operator had asked not to.
- **A full-screen interface** (D2): scrollback, selection and copying would have to be rebuilt.
- **Delivering reports at once after a restart** (D6): a turn would run before anybody has typed, which D13 of
  *Decisions Locked* excludes in spirit.
- **Running waiting prompts after a restart** (D7): they were written for a moment that has passed.
- **Dropping a report whose turn failed** (D10): after one outage of the provider the agent would never hear of the jobs
  that ended during it. **Sending it again at once**: it would fail again for as long as the outage lasts.
- **Letting a job ask on the terminal** (D11): its question would be written over the input line, and the operator's
  typing goes to trellis.
- **A key that interrupts a turn** (D8): useful, but it is behaviour nobody has specified yet.

The alternatives to D1, D3, D4, D5, D9 and D12 are in the round's `research.md`.

## Consequences

- Every choice above is visible to the operator or to the agent, and changing one is a later round.
- `tellme` stays unchanged; trellis depends on `-r`, `--`, `TELL_ME_HOME`, the two output streams and the exit code.
- Whether a model takes a wake prompt as an event is a sample with one model, not a proof.
- trellis ends what it can find: the descendants of what is running, and everything in the sessions of running and ended
  turns and jobs. A process that has moved into a session of its own and lost its parent is not found.
- When trellis itself is killed it ends nothing. The next start says that what was running may still be running; it does
  not look for it.

## Forward (non-blocking)

- A limit on waiting reports and on the size of a job's output, when a job floods for the first time (unknown U5).
- A key that interrupts a turn, when the operator misses it.
