# ADR 0002 — What trellis is built on

- **Status**: Accepted — for D1, trellis rests. What it would be built on when it is taken up again is not decided
- **Date**: 2026-12-25
- **Deciders**: the operator; drafted by an agent
- **Supersedes**: — (the direction described below would change D7 and D15 of *Decisions Locked* in [STATUS.md](../../STATUS.md), and D3 of [ADR 0001](0001-first-slice-choices.md))
- **Related**: [issue #14](https://github.com/gosharplite/trellis/issues/14) · `gosharplite/tellme` issue #216

## Context

trellis starts `tellme` once for every turn and reads what it prints. After seven rounds the operator stopped to look at
the whole:

- "I think we are building castles in the sand."
- "The wrong foundation and too much polish are bad. trellis is worth it."
- "tellme might not be good for trellis."
- "tellme has user interaction (UI) and AI calling (agent loop), it conflict with trellis."

**Too much polish.** Only round 001 built something new. Rounds 002 to 007 were repairs, most of them of faults that
reviews and tests had found and nobody had met in use. Watches, timers, sub-agents and workflows are still not built.

**The wrong foundation.** Two programs each have a user interface, and trellis has to read the one to draw the other. It
infers from printed text what `tellme` knows: which line is the reply, what ends a turn. Issue #14, where the end of a turn
stands inside its reply, follows from that. And `tellme` answers one prompt and exits, while trellis is to live on:

| trellis would need | `tellme` today |
|:---|:---|
| To stop a turn, or add something to it, while it runs | One prompt goes in, nothing more until it exits |
| To show an answer while it is written | The whole answer at the end; the models are not asked for a stream |
| Sub-agents with their own task, tools and limits | One run on one workspace |
| To ask before something risky | No permission layer |

## What was found in the code

Read in `tellme` at `8ea9cb3`; nothing was run.

- **The engine and the user interface are already apart.** Command line and interface are about 5,100 lines without tests;
  the rest (agent loop, models, tools, history, configuration) about 10,800, and nothing in it refers to the interface.
- The loop takes a prompt and the earlier conversation, returns a result, and can be cancelled by its caller. It tells an
  observer about every call of a model and every use of tools.
- Adding something to a running turn, and showing an answer while it is written, are not there. They would be new work.
- The engine is Go, in packages that another repository cannot import as they are.

## Decision

**D1 — trellis rests.** Agreed by the operator on 2026-12-25. The program stays as it is and is not deleted; no round is
started, and issue #14 and the open findings are not worked on.

*Why.* The discussion went on to turn the relation round: the operator asked for trellis "as a bash tool for tellme to use",
and then: "But tellme can use existing bash tool to do what trellis will do, correct?" It can, nearly all of it: start a
command in the background, look at its log, wait for it, give another workspace a task. The operator: "Maybe trellis is not
really needed, since tellme has all the bash world."

*What bash inside `tellme` cannot do* is the one thing left for trellis: it works only while `tellme` runs. When a turn is
over nobody is there to notice the end of a job and start a turn, or to keep the operator's prompts and such reports in
order. No real situation has been named in which that was needed.

*What brings trellis back:* the operator misses, in real work and more than once, that the agent goes on by itself while
nobody is typing. Then that need says what to build, and the questions below are answered first, in a new ADR.

*Not tried:* the shell lines this rests on were not run through the command tool of `tellme`.

### What was proposed before that, and is not decided

**One engine, two fronts.** The agent loop with its models, tools and history is the engine. `tellme`
stays one front, one prompt and exit, and behaves as today. trellis is the other: long-lived, with the screen, the jobs and
their reports. It calls the engine and never reads `tellme`'s screen.

How trellis reaches the engine is open:

| | A — trellis in Go (the agent's recommendation) | B — trellis stays in Rust |
|:---|:---|:---|
| How | Uses the engine directly, in the repository of `tellme` or with the engine as a library | Talks to the engine as a second long-lived process |
| For | One language, one process, nothing to translate | The Rust program is kept |
| Against | About 3,400 lines of Rust, unit tests included, are replaced; the scenarios, which describe behaviour, can be carried over | A protocol to design and keep, and two programs that have to match: a new wall where the wall is the problem |

## If trellis goes on showing what `tellme` prints

Discussed later the same day, starting from issue #14. This is about today's trellis; it settles the order on the screen and
none of the four needs above. Nothing of it was tried.

**Why the order is lost.** `tellme` writes in the right order, the answer on standard output and everything else on standard
error. trellis gives it two pipes and reads each with a thread of its own. Each pipe keeps its order; nothing says what came
first between the two. In a terminal both go to the same place, so nobody sees this there. The operator asked: "Why not go
straight to trellis?", and then: "Why can't trellis use a real terminal output to show tellme?"

It can. The difficulty of a real terminal is that two programs then draw on one screen: `tellme` rewrites its own line, and
trellis keeps a status line and an input line below.

| | Right order | `tellme`'s own look | Typing while a turn runs | Effort |
|:---|:---|:---|:---|:---|
| **One pipe for both** | Yes | No; progress and answer look the same | Yes | Small; trellis gets smaller |
| **trellis steps aside** and `tellme` writes to the operator's terminal | Yes | Yes | Not visibly, and no notice of a job either | Small |
| **trellis is a small terminal itself**, as `tmux` is | Yes | Yes | Yes | Large: colours, cursor, scrolling, window size |

- Two pipes were chosen in round 001. The program uses the difference for one thing: progress is shown dim, the answer is
  not. That is all one pipe gives up.
- **The agent recommends one pipe** for issue #14: the fault was met in real use, the repair takes code away, and it stands
  in the way of no later decision. The operator has not decided.
- The third way gives the best picture and puts one user interface into another, which is the conflict this record is about.
  With the engine used directly, trellis draws everything itself and that work would be lost.

## Alternatives considered

- **Leave it as it is** and keep trellis small, a front for prompts and background jobs. The cheapest, and enough if jobs
  that report are all that is wanted. The four needs above stay unmet.
- **An option `--events` in `tellme`**, one line for each event on one pipe. It would settle issue #14 and the end of a turn,
  and none of the four needs. The agent proposed it first; the two user interfaces would remain.
- **An agent engine of trellis's own.** Full freedom, and models, tools, history and costs to be built again. The likeliest
  to become the next castle.

## Open questions, for the operator

1. **What is trellis to do** on an ordinary day that `tellme` alone, or another agent program, does not? One or two real
   situations decide more than anything above.
2. **How firm is Rust?** It was the operator's choice, against the agent's recommendation of Go.
3. **May `tellme` be changed** so that its engine can be used by trellis, with its own behaviour untouched? D7 says it stays
   unchanged ("讓 tellme 單純的做現在的功能，不需變動").
4. **How much is `tellme`'s own look missed in trellis?** Much speaks for the engine used directly; little, and one pipe is
   enough for now.

## Next steps that were proposed, and rest too

1. **A trial to be thrown away**, in neither repository: a small Go program that uses the engine to hold a conversation,
   stop a turn halfway and take the report of one background job. It answers whether A is as simple as it looks.
2. **No more repair rounds until this is decided**, with one exception if the operator wants it: one pipe for issue #14, a very
   small round. Findings F4 and F5 wait.
3. **Afterwards, a repair needs a fault met in real use**, or one that loses data in ordinary use. Small repairs would not go
   through a whole AixBDD round; that needs a change of the rules in [README.md](../../README.md).

## Consequences of D1

- Long commands are the agent's own business again, by the shell. An instruction for a workspace of `tellme` was offered; the
  operator chose to have the record only.
- What the rounds left is kept: the program, its scenarios, which say how the resident part is to behave whatever it is built
  with, and these records.

## Consequences, if A is taken up one day

- Issue #14 is settled by the design, if one pipe has not settled it before. The code that reads and times
  `tellme`'s output goes away.
- What rounds 006 and 007 made for the output of jobs is still needed, because trellis starts the jobs itself.
- Not known: how much of the scenarios can be used unchanged, and what the change to `tellme` costs.
