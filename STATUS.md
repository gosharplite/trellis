# trellis — Status

> **Last updated**: 2026-12-24 (S3) · **Branch**: `main` · **Active plan**: none — the setup plan
> [docs/plans/2026-12-24-setup-and-onboarding.md](docs/plans/2026-12-24-setup-and-onboarding.md) is completed ·
> **Today's summary**: [docs/archives/session-summary/2026-12-24.md](docs/archives/session-summary/2026-12-24.md)

## Focus

The repository is bootstrapped and has its AixBDD constitution; **nothing of trellis is built**. Next is round 001.

## Queue

One flat list of tasks, one at a time. Statuses: `OPEN`, `next`, `DONE`, `REJECTED`. `next` is the single active task
and is the only row that carries the blue marker.

| Task | What | Status |
|:---|:---|:---|
| T1 | Write the constitution with `/axb-constitution`: `.agents/constitution/` with the decision surface `docs/decisions/`, English as project language, and the rules this repository already has. Done when the files the later skills read by name exist and the operator has accepted them. Accepted 2026-12-24, without `skills/axb-api-plan/openapi.md` (D18) | DONE |
| T2 | Round 001 — the conversation screen plus one background job that reports (the first slice of `gosharplite/tellme` issue #216). Done when its pull request to `main` is open with `make check` green | 🔵 next |

## Decisions Locked

One line per decision; the reasoning is in the plan or issue named.

| # | Decision | Locked | Where |
|:---|:---|:---|:---|
| D1 | Governance is the SOP's five pillars; a product round is planned in `specs/plans/NNN-<slug>/`, `docs/plans/` holds governance changes only | S1 | setup plan |
| D2 | A domain model is carried from day one | S1 | setup plan |
| D3 | Rounds are done by tellme agents and by Claude sessions; in a round one AI usually takes both roles, PM and RD | S1 | setup plan |
| D4 | `main` plus one branch per round; only the operator merges; no `dev` branch for now | S1 | setup plan |
| D5 | The repository stays public; a written rule and a counts-only scan keep private names out of its records | S1 | setup plan |
| D6 | The Rust toolchain is installed on the Linux workstation only, for now | S1 | setup plan |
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

## Environment & Tooling

| Item | Value | Source |
|:---|:---|:---|
| Language toolchain | Rust stable — `rustc` 1.100.1, `cargo` 1.100.1, with `clippy` and `rustfmt` | measured — the Linux workstation (Ubuntu 24.04, x86_64), 2026-12-24 |
| Toolchain on the Mac | not installed | measured, 2026-12-24 |
| `tellme` | runs a turn without its interactive interface and continues the workspace's history; the reply alone is on standard output | measured — two real runs, 2026-12-24; recorded in issue #216 |
| `modelith` | v0.4.1 | measured — the Linux workstation, 2026-12-24 |
| `uv` | 0.12.5 | measured — the Linux workstation, 2026-12-24 |
| Skills | the `axb-*` skills of `aixbdd-en` | sourced from the `tellme` repository's README |

## Known Unknowns

| # | Unknown | Why it matters | Blocks |
|:---|:---|:---|:---|
| U1 | How a screen is specified and tested, when the executable specs assert only standard output, standard error, exit code and files | The queue rules need seams beside the screen (the `trellis` commands, the state folder, a stand-in `tellme`, perhaps a mode without a terminal) | T2 — research |
| U2 | ~~How a Claude session loads the `axb-*` skills (they are user-invoked only)~~ — **settled 2026-12-24**: on the Linux workstation a session-start hook, kept outside this repository, gives a Claude session in this repository an index of the skills; it reads a skill in full when the operator names it or a round's next step calls for it. A tellme agent gets the skills from its workspace template. Seen in a new session on 2026-12-24 (S3): the index arrived with 28 skills | Both kinds of agent must be able to run a round | — |
| U3 | Which Gherkin runner runs the specs in Rust, and how it selects by module, feature and scenario from `specs/truth/features/cli/` | A mandatory question of the research step; it shapes the test crate | T2 — research |
| U4 | The wake prompt's wording, and whether the model reliably treats it as an event | The operator's consent must not be inferred from a report | T2 |
| U5 | Limits: how many reports may wait, a job that floods, how long a watch may live | Open in issue #216 | later rounds |
| U6 | Work that reports many times (a watch), timers, sub-agents, workflows | Named as features, not designed | later rounds |
| U7 | Safety: `tellme` has no security layer, so whoever can cause a report can cause a turn | To be settled before any outside source is connected | later rounds |
| U8 | A bare `tellme` run by hand on a workspace a trellis is serving bypasses the queue | Left as a rule of use in issue #216 | — |
| U9 | The licence | The repository is public and has none; the operator has decided nothing | — |

## Handoff

**From S3 (2026-12-24).** Branch `main`. The constitution is accepted (**T1** is done) and nothing blocks **T2**. The
next step is round 001, which the operator starts with `/axb-specify`; read `gosharplite/tellme` issue #216 first. The
check that T2 is the active task:

```bash
awk '/^[> ]*[`]{3}/{f=!f;next} !f' STATUS.md | grep -E "^\|.*\| *🔵" | cut -d'|' -f2     # expect: " T2 "
```
