# trellis

**The long-lived process around `tellme` turns.** [`tellme`](https://github.com/gosharplite/tellme) is an agent
command-line program in which one turn is one process: prompt in, agent loop, reply, exit. trellis sits above it,
unchanged, and gives a tellme agent what a long-lived agent front has:

- it **owns the terminal** as the conversation screen;
- it takes **every prompt for one workspace** — the operator's typing and the reports of background jobs;
- it starts **one `tellme` turn at a time**, the operator's prompt ahead of waiting reports;
- a job an agent puts in the background **reports back**, and that report starts a turn without anyone typing.

**Status: nothing is built yet.** The design and the first slice are recorded in
[`gosharplite/tellme` issue #216](https://github.com/gosharplite/tellme/issues/216); the vocabulary and the rules decided
so far are in the [domain model](docs/domain-model/trellis.modelith.md). It will be written in Rust.

> **For an AI agent starting a session:** read [SESSION-BOOTSTRAP.md](SESSION-BOOTSTRAP.md) first, and end with
> [SESSION-CLOSEOUT.md](SESSION-CLOSEOUT.md).

## Layout

```
trellis/
├── README.md                 this file
├── SESSION-BOOTSTRAP.md      start of every session
├── SESSION-CLOSEOUT.md       end of every session
├── STATUS.md                 live state: focus, the task queue, decisions locked, inventory, unknowns
├── MESSAGES.md               rulings, parked findings, SOP feedback
├── .gitignore
├── docs/
│   ├── plans/                dated plans for GOVERNANCE changes        YYYY-MM-DD-<slug>.md
│   ├── archives/session-summary/   one file per date, one section per session (## S<n> · …)
│   ├── decisions/            ADRs and their index
│   └── domain-model/         trellis.modelith.yaml (source) + trellis.modelith.md (generated, never edited by hand)
│
│   — created later, each by its owner —
├── .agents/constitution/     by /axb-constitution
├── specs/plans/NNN-<slug>/   one package per PRODUCT round, by /axb-specify; frozen after delivery
├── specs/truth/              the single source of truth, changed only by the owning skill
└── Cargo.toml, src/, tests/, Makefile      by round 001
```

## Governance

This repository follows **`SOP-Setup-New-Repository.md` v1.12 @ `65dff7b`** (the operator's standard procedure for a
governed repository): the five pillars above, numbered sessions, a closeout that never ends on a red gate.

**Deliberate differences from that SOP:**

| Difference | Why |
|:---|:---|
| A product round is planned in its AixBDD package `specs/plans/NNN-<slug>/`, not in `docs/plans/`. `docs/plans/` holds governance changes only. | The operator's decision. The package is the fuller plan and is what the skills read. |
| `docs/decisions/` (ADRs) is carried from day one, beside the *Decisions Locked* ledger in `STATUS.md`. | The AixBDD constitution must name a decision surface. The ledger keeps the one-line rule; an ADR keeps the reasoning. |
| No host profile files keyed by host name. The bootstrap prints OS, architecture and tool versions every session, and no record names a host. | The public-records rule below. |
| A sixth mandatory read: the rendered domain model. | The operator's decision; it is counted in the closeout's `READS` total. |

### How product work is done

Product behaviour changes only through an **AixBDD round**, with the `axb-*` skills of
[`aixbdd-en`](https://github.com/gosharplite/aixbdd-en) — the same method `tellme` is built with:

`/axb-specify` → (`/axb-clarify-over-specs`) → `/axb-spec-by-example` → `/axb-ui-plan` → `/axb-technical-research` →
`/axb-system-analysis` → `/axb-dsl-refine` → `/axb-tasks` → `/axb-implement` (through `/axb-bdd`: red → green → refactor).

- One package per round in `specs/plans/NNN-<slug>/`; a delivered package is frozen. A later change is a new round.
- `specs/truth/**` is the single source of truth and is changed only by the skill that owns each part; nobody creates
  it by hand.
- A round is done by one AI — a tellme agent or a Claude session — which usually takes both roles, PM and RD, in turn.
  Only the PM step changes `spec.md`: an AI that finds a spec problem while in an RD step goes back to the PM step.
- No vibe coding: no product code outside a round's tasks.

### Branches

| Branch | For |
|:---|:---|
| `main` | The one line. Governance and docs-only commits go straight to it. |
| `NNN-<slug>` | One per product round, off `main`. The round ends in a pull request to `main`. |

**Only the operator merges.** An agent stops at "pull request open"; it never merges and never pushes a round's code
to `main`. There is no `dev` branch yet (the operator's decision); one is added, by a governance plan, when trellis is
in real use.

### When a plan is required

| Change | Needs |
|:---|:---|
| Product behaviour | A round: its package in `specs/plans/NNN-<slug>/` |
| A rule, gate, probe or decision in a pillar file; adding or retiring a pillar; anything outside this repository | A dated plan in `docs/plans/`, approved before execution |
| A trivial repair (a broken link, a typo, a stale cross-reference — no rule, gate, probe, decision or measured value changes) | The operator's go-ahead and a line in the session summary |
| The closeout's routine items, once the operator has asked for the closeout | Nothing more |

### Public records rule

This repository is **public**. No record in it — a summary, `STATUS.md`, `MESSAGES.md`, a plan, a spec, a commit
message — names a machine, a cloud project, an internal domain, a person or an e-mail address. The operator is "the
operator"; machines are "the Linux workstation" and "the Mac". The operator's decisions are quoted in their own words,
except where those words would break this rule. The closeout scans every session for secret shapes and for private
names, printing counts only ([SESSION-CLOSEOUT.md](SESSION-CLOSEOUT.md), item 5).

### Retention budgets

The SOP's defaults: `STATUS.md` ≤ 16,000 bytes · `MESSAGES.md` ≤ 24,000 bytes, keeping its findings index and the
sections of the three most recent sessions that wrote to it. Raising a budget takes an operator decision recorded here
with its date.

### The domain model's authority

[docs/domain-model/trellis.modelith.md](docs/domain-model/trellis.modelith.md) is **canonical vocabulary until
`specs/truth/` exists**: sessions use its names and keep its invariants. From the round that creates `specs/truth/`
it is descriptive and subordinate to truth; when the two differ, one is updated in the same change.
