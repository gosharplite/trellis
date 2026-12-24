# trellis — Status

> **Last updated**: 2026-12-24 (S13) · **Branch**: `main` · **Active plan**: none — the setup plan
> [docs/plans/2026-12-24-setup-and-onboarding.md](docs/plans/2026-12-24-setup-and-onboarding.md) is completed ·
> **Today's summary**: [docs/archives/session-summary/2026-12-24.md](docs/archives/session-summary/2026-12-24.md)

## Focus

Round 001 built the first slice of trellis, the conversation screen and background jobs that report, and is merged. Its
choices are [ADR 0001](docs/decisions/0001-first-slice-choices.md) (*Accepted*). Round 002 made the gate pass on
macOS and is merged ([pull request #5](https://github.com/gosharplite/trellis/pull/5)); it changed no behaviour of trellis. Round 003
repaired two checks that failed now and then and is merged ([pull request #7](https://github.com/gosharplite/trellis/pull/7)); it changed no line of the program. Round 004 (T6) is running.

Since S7 the Rust toolchain is on the Mac too, since S8 `uv`. Since round 002 every scenario passes on both
machines; the two checks that failed now and then on the Mac (findings F2 and F3) were repaired in round 003.

## Queue

One flat list of tasks, one at a time; closed rows are in [docs/archives/status/closed.md](docs/archives/status/closed.md). Statuses: `OPEN`, `next`, `DONE`, `REJECTED`. `next` is the single active task
and is the only row that carries the blue marker.

| Task | What | Status |
|:---|:---|:---|
| T3 | Later rounds — three weaknesses of trellis that lose data in ordinary use, described in [issue #9](https://github.com/gosharplite/trellis/issues/9); all three are from the [first review](https://github.com/gosharplite/trellis/pull/2#pullrequestreview-6491594608) of round 001. In the order proposed, one round each: give the prompt to `tellme` on standard input · a terminal that stops reading loses the end of a reply and blocks trellis · a job can wipe its own log. The other eight items the reviews left (what a killed trellis left running, its socket folder, a report that keeps failing, a prompt that looks cut off, the test for saving before showing, `ESC b` and `ESC f`, an unreadable log, an ignored `SIGHUP`) were set aside by the operator on 2026-12-24 and stay described in [issue #8](https://github.com/gosharplite/trellis/issues/8), closed. The four scenarios that failed on macOS were task T4, round 002, closed in S10. Findings F2 and F3 were task T5, round 003, closed in S12 | OPEN |
| T6 | Round 004 — the prompt reaches `tellme` on standard input: the first item of [issue #9](https://github.com/gosharplite/trellis/issues/9), taken out of T3. Done when its pull request to `main` is open with `make check` green on the Mac; before the merge the gate and the private-names scan are run on the Linux workstation, over the round's branch | 🔵 next |

## Decisions Locked

One line per decision; the reasoning is in the plan or issue named.

| # | Decision | Locked | Where |
|:---|:---|:---|:---|
| D1 | Governance is the SOP's five pillars; a product round is planned in `specs/plans/NNN-<slug>/`, `docs/plans/` holds governance changes only | S1 | setup plan |
| D2 | A domain model is carried from day one | S1 | setup plan |
| D3 | Rounds are done by tellme agents and by Claude sessions; in a round one AI usually takes both roles, PM and RD | S1 | setup plan |
| D4 | `main` plus one branch per round; only the operator merges; no `dev` branch for now | S1 | setup plan |
| D5 | The repository stays public; a written rule and a counts-only scan keep private names out of its records | S1 | setup plan |
| D6 | The Rust toolchain is installed on the Linux workstation and, since 2026-12-24, on the Mac | S1, changed S7 | setup plan; [the Mac's plan](docs/plans/2026-12-24-rust-toolchain-on-the-mac.md) |
| D7 | `tellme` stays unchanged; trellis is the long-lived process, a `tellme` run is the managed turn | before S1 | issue #216 |
| D8 | trellis owns the terminal as the conversation screen | before S1 | issue #216 |
| D9 | Everybody reports to the main workspace; trellis takes every prompt — the operator's too — and shows every report | before S1 | issue #216 |
| D10 | What is woken for is background work that has a report to handle; work with nothing to report needs no trellis | before S1 | issue #216 |
| D11 | The operator's prompt never interrupts a running turn, but goes ahead of waiting reports | before S1 | issue #216 |
| D12 | One report, one turn — waiting reports are not merged | before S1 | issue #216 |
| D13 | When the terminal closes, running jobs end with trellis; the state stays on disk; nothing is re-run automatically | before S1 | issue #216 |
| D14 | The workspace set-up command stays as it is; `trellis` is started after it, on the workspace it chose | before S1 | issue #216 |
| D15 | A repository of its own, written in Rust | before S1 | issue #216 |
| D16 | The first slice is the conversation screen plus one background job that reports | before S1 | issue #216 |
| D17 | A Claude session gets the `axb-*` skills as an index at session start and reads a skill in full when it is used; a tellme agent gets them from its workspace template | S2 | summary S2 |
| D18 | The constitution is `.agents/constitution/`: the root file, `shared.md` and six artifact files; `openapi.md` is left out until a round needs a web API | S3 | `CONSTITUTION.md`, III |
| D19 | The choices of the first slice, among them: after a restart no prompt runs again, and a report whose turn was cut off is shown and not sent again | S5 | [ADR 0001](docs/decisions/0001-first-slice-choices.md) |

## Environment & Tooling

| Item | Value | Source |
|:---|:---|:---|
| Language toolchain | Rust stable — `rustc` 1.100.1, `cargo` 1.100.1, with `clippy` and `rustfmt` | measured — the Linux workstation (Ubuntu 24.04, x86_64), 2026-12-24 |
| Toolchain on the Mac | Rust stable — `rustc` 1.100.1, `cargo` 1.100.1, with `clippy` and `rustfmt`; no shell profile edited, a session sources `~/.cargo/env` | measured — the Mac (macOS 27.2.1, arm64), 2026-12-24 |
| Code gate on the Mac | `make check` passes since round 002, and 20 times in a row since round 003 repaired the two checks of findings F2 and F3: since round 004 30 unit tests, 77 scenarios, 262 steps; before round 002, 4 of the then 72 scenarios failed there ([the plan's record](docs/plans/2026-12-24-rust-toolchain-on-the-mac.md)) | measured — the Mac, 2026-12-24: after the merge of round 002, the 20 runs on the branch of round 003, and 5 runs on the branch of round 004 |
| `tellme` | runs a turn without its interactive interface and continues the workspace's history; the reply alone is on standard output | measured — two real runs, 2026-12-24; recorded in issue #216 |
| Code gate | `make check`: format, `clippy`, unit tests, the features against the built program; about 30 s after the first build | measured — the Linux workstation, 2026-12-24 |
| `modelith` | v0.4.1 | measured — the Linux workstation, 2026-12-24 |
| `uv` | 0.12.5 | measured — the Linux workstation, 2026-12-24 |
| `uv` on the Mac | 0.14.0, from Homebrew; the DSL audit script of `aixbdd-en` starts under it ([the plan](docs/plans/2026-12-24-uv-on-the-mac.md)) | measured — the Mac, 2026-12-24 |
| Skills | the `axb-*` skills of `aixbdd-en` | sourced from the `tellme` repository's README |

## Known Unknowns

| # | Unknown | Why it matters | Blocks |
|:---|:---|:---|:---|
| U1 | ~~How a screen is specified and tested, when the executable specs assert only standard output, standard error, exit code and files~~ — **settled in round 001**: the built program runs in a pseudo-terminal, a terminal emulator reads the screen, and a stand-in plays `tellme` (`research.md`, Decision 3) | The queue rules need seams beside the screen | — |
| U2 | ~~How a Claude session loads the `axb-*` skills (they are user-invoked only)~~ — **settled 2026-12-24**: on the Linux workstation a session-start hook, kept outside this repository, gives a Claude session in this repository an index of the skills; it reads a skill in full when the operator names it or a round's next step calls for it. A tellme agent gets the skills from its workspace template. Seen in a new session on 2026-12-24 (S3): the index arrived with 28 skills | Both kinds of agent must be able to run a round | — |
| U3 | ~~Which Gherkin runner runs the specs in Rust, and how it selects by module, feature and scenario from `specs/truth/features/cli/`~~ — **settled in round 001**: the crate `cucumber`; `make bdd ARGS="--input <glob>"` or `--name <regex>` | It shapes the test crate | — |
| U4 | Whether models reliably treat the wake prompt as an event. The wording is fixed in round 001; one model was asked once, with a job that printed a consent, and did not take it for the operator's | The operator's consent must not be inferred from a report | — |
| U5 | Limits: how many reports may wait, a job that floods, how long a watch may live | Open in issue #216 | later rounds |
| U6 | Work that reports many times (a watch), timers, sub-agents, workflows | Named as features, not designed | later rounds |
| U7 | Safety: `tellme` has no security layer, so whoever can cause a report can cause a turn | To be settled before any outside source is connected | later rounds |
| U8 | A bare `tellme` run by hand on a workspace a trellis is serving bypasses the queue | Left as a rule of use in issue #216 | — |
| U9 | The licence | The repository is public and has none; the operator has decided nothing | — |

## Handoff

**From S13 (2026-12-24).** Round 003 is merged ([pull request #7](https://github.com/gosharplite/trellis/pull/7)) and
issue #6 is closed: the two checks that failed now and then on the Mac wait for what they started, and `make check`
passed there 20 times in a row, twice. What made a turn slow to start on the Mac on that evening was not found; the
operator accepted closing the issue with that open. If the unit test of a turn that writes without end fails again with
`no line came from the turn`, that is a new finding. A session on the Mac still lacks the private-names pattern file; a
round done on the Mac is scanned on the Linux workstation before its pull request is merged, as rounds 002 and 003
were. No task is active until the operator names the next one; the one that waits is **T3**, since S13 the three items
of [issue #9](https://github.com/gosharplite/trellis/issues/9), of which the prompt on standard input is proposed first. The check that no task is
active:

```bash
awk '/^[> ]*[`]{3}/{f=!f;next} !f' STATUS.md | grep -E "^\|.*\| *🔵" | cut -d'|' -f2     # expect: nothing
```
