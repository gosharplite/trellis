# Technical Research: The prompt on standard input

`tellme` was measured on 2026-12-24 on the Mac (macOS 27.2.1, arm64): the installed program, which reports its version as `tellme dev` (built on 2026-12-11), with the source read beside it at commit `f761f56` of its repository (`internal/cli/prompt.go`). Each run had a fresh `TELL_ME_HOME` with one configuration file, and a local stand-in for the provider that records the request it gets — the one of `tellme`'s own end-to-end tests. No model was called. "Arrived" below means: the text of the last user message in the request the stand-in recorded.

The three mandatory questions of this skill (ends, BDD runner, test strategy) were decided in round 001 and stand. No gap of this research changes a requirement, so `/axb-clarify` was not entered.

## Decision 1: A turn is `tellme -r`, with the prompt on its standard input

- **Decision**: trellis starts `tellme -r` with no further argument and writes the prompt to its standard input, then closes it. This replaces `tellme -r -- <prompt>` with standard input from `/dev/null` (round 001, Decision 6).
- **Rationale**, measured:

  | Run | Exit code | Arrived |
  | --- | --- | --- |
  | `tellme -r -- "- say pineapple"`, standard input from `/dev/null` (the way of round 001) | 0 | `- say pineapple` |
  | `tellme -r`, standard input `say pineapple` | 0 | `say pineapple` |
  | `tellme -r`, standard input `--new is a flag, is it not?` | 0 | the same text; no flag was taken from it |
  | `tellme -r`, standard input `-c nothing.yaml -l` | 0 | the same text |
  | `tellme -r`, standard input 300,000 bytes | 0 | 300,000 bytes, the same |
  | `tellme -r`, standard input with blanks and empty lines at both ends | 0 | the text without the blanks at its ends; lines and blanks inside kept |
  | `tellme -r -- "from the argument"`, standard input `from standard input` | 0 | `from the argument`, a line break, `from standard input` |

  So standard input alone carries a prompt, nothing on it is taken for a flag, and the `--` of round 001 is no longer needed. An argument and standard input together are joined; trellis gives no argument, so that nothing is added.
- **Alternatives considered**:
  - Keeping the argument and adding standard input for long prompts only: two ways for one thing, and short prompts would stay readable with `ps`.
  - A file with the prompt, named on the command line: `tellme` has no such option, and trellis works with `tellme` as it is (decision D7).

## Decision 2: The limit is 1,048,576 bytes, and trellis keeps it

- **Decision**: trellis does not send an operator's prompt of more than 1,048,576 bytes. It says so, with the size and the limit, and leaves the text on the input line.
- **Rationale**, measured:

  | Standard input | Exit code | Arrived |
  | --- | --- | --- |
  | 1,048,576 bytes | 0 | 1,048,576 bytes, the same |
  | 1,048,577 bytes | 0 | 1,048,576 bytes: the last byte is gone |
  | 1,200,000 bytes | 0 | 1,048,576 bytes |

  `tellme` reads at most 1 MiB and drops the rest **without a word and with exit code 0**. The source says the same: `maxStdinBytes = 1 << 20`, read through a limited reader. A prompt that is sent although it is longer would reach the agent cut off, and neither the operator nor the agent could know.
- The limit counts bytes as `tellme` reads them, before it removes blanks from the ends. trellis counts the bytes of the text as it will write it.
- **Alternatives considered**:
  - Sending it and warning: the agent would still work on a text that ends in the middle.
  - Cutting it in trellis and sending the first part: the same loss, only made by trellis.
  - Splitting it over several turns: the agent would answer each part by itself.

## Decision 3: trellis never starts `tellme` without a prompt

- **Decision**: unchanged from round 001, and now needed for a second reason: a line with nothing but blanks is not sent.
- **Rationale**, measured: `tellme -r` with an empty standard input, or with blanks only, sends no request, prints `configuration: ready` and where its workspace is, and ends with exit code 0. With the prompt as an argument that could not happen unnoticed; on standard input an empty prompt would look like a reply.

## Decision 4: The prompt is written by a thread of its own

- **Decision**: after starting the process, trellis hands the prompt and the writing end of the pipe to a thread, which writes and closes. The loop does not wait for it. An error of the writing — `tellme` ended before it had read everything — is dropped: the end of the process is what trellis acts on.
- **Rationale**: a pipe takes about 64 KiB before the writer has to wait for the reader. A prompt of 1 MiB written by the loop would stop the screen, the keys and `trellis bg` until `tellme` has read it (EC-004). Rust ignores `SIGPIPE` in a program by default, so a write to a `tellme` that is gone returns an error and does not end trellis (EC-003).
- **Alternatives considered**:
  - Writing in the loop without blocking, piece by piece: more states in the loop for the same result.

## Decision 5: What a command of the agent finds on standard input

- **Decision**: nothing changes on purpose. `tellme` and what it starts had `/dev/null` as standard input; now they have a pipe that is at its end once the prompt has been read.
- **Rationale**: a program that reads standard input gets "end of input" in both cases. A turn still has no terminal (round 001, Decision 8), so nothing can wait for the operator there.
- **Not measured**: whether `tellme` passes its own standard input on to the commands it runs. With either answer a read ends at once.

## Decision 6: The stand-in takes the prompt as `tellme` does, and refuses every other call

- **Decision**: the stand-in for `tellme` in the tests accepts exactly `tellme -r`, reads its standard input to the end and records it byte for byte. Any other call — the one of round 001 included — is noted as refused, and the steps fail on that.
- **Rationale**: this is what makes "no part of a prompt among the arguments" (FR-001, SC-003) a claim that every scenario checks, not one scenario.
- The stand-in does not cut at 1 MiB as `tellme` does. It records what arrives, so that a scenario sees exactly what trellis wrote.

## Decision 7: The limit is tried at its edge, through the terminal

- **Decision**: one scenario pastes 1,048,577 characters, sees the refusal, deletes one character and sends 1,048,576. It runs through the pseudo-terminal like every other scenario.
- **Rationale**: it is the only way to see all three things at once — nothing is sent, the text is kept whole, and exactly the limit passes. The cost was measured before it was chosen: with the two scenarios of the limit and the one of 300,000 characters, the features take about 19 s on the Mac where they took about 13 s.
- **Alternatives considered**:
  - A smaller limit in a test build: the limit tried would not be the limit shipped.

## The built program with the real `tellme`

Run on the Mac on 2026-12-24, after the change: the built `trellis` in a pseudo-terminal, the installed `tellme` (the one measured above) found on its search path, and the local stand-in for the provider. No model was called.

| What was typed into trellis | On the screen | What the provider's stand-in got |
| --- | --- | --- |
| `say pineapple`, Enter | the reply | 13 bytes, `say pineapple` |
| a paste of 300,000 bytes, Enter | the reply | 300,000 bytes, the same at both ends |
| a paste of 1,048,577 bytes, Enter | `the prompt is too long: 1,048,577 bytes, at most 1,048,576…` | nothing: two requests in all |

So the change works with `tellme` as it is, not only with the stand-in of the scenarios (FR-008).

## What is not known

- `tellme` on the Linux workstation was not measured by the session that did the round. The reviewing session measured it there, at commit `8ea9cb3` of `tellme`: 1,048,576 bytes arrived whole, nearly all of them in characters of three bytes, and 1,048,577 were refused by trellis.
- How a real model takes a prompt of 1 MiB. That is a matter of the provider, not of trellis.
- On macOS a single argument of 300,000 bytes is accepted (measured: it arrived whole); the limit of 128 KiB for one argument that the review saw is Linux's. The failure this round repairs was therefore not seen on the Mac before the change. The reviewing session saw it on Linux on `main` — `Argument list too long` for a paste of 300,000 bytes — and saw the same paste arrive whole on this branch.
