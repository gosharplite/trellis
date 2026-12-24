Date: 2026-12-24 10:06:38 CST

# Setup and onboarding — bootstrap the trellis repository

> **Status**: ✅ COMPLETED 2026-12-24 (approved by the operator: "照這份計畫執行"; execution record in §9) · **Scope**: this repository only
> (governance files, the ADR folder, the domain model, a first session summary). No product code, no `specs/`, no change to
> any other repository.

## 1. Discovery & Context

Every reading was taken on 2026-12-24 (Asia/Taipei) on the Linux workstation the work is done on.

| Fact | Reading | How measured |
|:---|:---|:---|
| The SOP followed | `SOP-Setup-New-Repository.md` **v1.12 @ `65dff7b`**; the checkout is level with its remote | the SOP's Step 0 pre-flight (`git fetch`, `git status -sb`, the version line, `git log -1 --format=%h`) |
| This repository | one commit, `11470a6 Initial commit`; branch `main`, level with `origin/main`; remote on GitHub, **public**, no licence file | `git log --oneline`, `git status -sb`, `gh repo view` |
| The boilerplate | `README.md`, 9 bytes (`# trellis`), 0 `TODO` lines — it carries no project information | `wc -c`, `grep -c TODO` |
| Commit identity | `user.name` and `user.email` are set | `git config` |
| Host | Ubuntu 24.04.5 LTS, x86_64 | `/etc/os-release`, `uname -m` |
| Toolchain | `rustc` 1.100.1, `cargo` 1.100.1 (stable, installed today with `rustup` into the home folder; `clippy` and `rustfmt` present; a hello program built and ran) | `rustc --version`, `cargo run`, `cargo clippy`, `cargo fmt --check` |
| Other tools | `git`, `gh`, `make`, `python3`, `uv` 0.12.5, `modelith` v0.4.1 | `command -v`, `--version` |
| The program it will drive | `tellme` runs a turn without its interactive interface (`tellme -c <config> -r "<prompt>" < /dev/null`, workspace from `TELL_ME_HOME`), the next run continues the workspace's history, a command run by the agent sees the run's environment, and the reply alone is on standard output | two real runs on 2026-12-24; recorded in `gosharplite/tellme` issue #216 |

What trellis is, and the design decisions already taken, are recorded in `gosharplite/tellme` issue #216 (the design
record and the first slice). This plan sets up the repository; it decides nothing about the product.

### The operator's decisions this plan carries out (2026-12-24)

| # | Decision | Their words |
|--:|:---|:---|
| S1 | Governance: the SOP's five pillars; a product round is planned in its package under `specs/plans/` | "SOP's five pillars with product rounds in specs/plans" |
| S2 | A domain model from day one | "Include the domain model from day one." |
| S3 | Rounds are done by tellme agents and by Claude sessions; in a round PM and RD are usually one AI | "Both tellme agents and Claude sessions." · "是說 PM/RD 通常都是由一個 AI 來做。" |
| S4 | `main` plus one branch per round; no `dev` branch for now | "了解，先不設 dev" |
| S5 | The repository stays public; a written rule and a scan keep private names out of its records | "維持公開，訂明文規則加掃描" |
| S6 | The Rust toolchain is installed on the Linux workstation only, for now | the option chosen (their words name the machine, so they are not quoted here — rule 4.4) |

Earlier decisions (the name, Rust, a repository of its own, the first slice) are in issue #216.

## 2. Impact Analysis

- **Changes:** files are added to this repository and its boilerplate `README.md` is replaced. Eleven commits on `main`,
  pushed.
- **Does not change:** `tellme` or any other repository; any running system; any cloud resource. No product code is
  written and no `specs/` tree is created — the AixBDD skills create those in round 001.
- **Depends on it:** every later session reads the files this plan creates.
- **Rollback cost:** low — see §7. The repository is public, so a pushed commit has been visible; nothing in this plan
  is secret.

## 3. Documentation Sync (before execution)

None outside this repository. This plan is committed before the artifacts it authorises (commit 2 in §4).

## 4. Step-by-Step Breakdown

### 4.1 What is created

```
trellis/
├── .gitignore                     secrets, shell history, caches, editor files + Rust's /target
├── README.md                      mission, layout, governance (below), the public-records rule, the plan threshold
├── SESSION-BOOTSTRAP.md           Reads 1–6 for any agent, the rules, contextual reads
├── SESSION-CLOSEOUT.md            step 0 + the 7 items, the counts-only scan, the modelith gate, retention
├── STATUS.md                      focus, a flat task queue (one row marked 🔵 next), decisions locked, inventory, unknowns
├── MESSAGES.md                    rulings, parked findings (F<n>), SOP feedback
└── docs/
    ├── plans/2026-12-24-setup-and-onboarding.md        this file
    ├── archives/session-summary/2026-12-24.md          ## S1 · mutating · <HH:MM CST> · bootstrap
    ├── decisions/README.md                             the ADR index and conventions (no ADR yet)
    └── domain-model/trellis.modelith.yaml + trellis.modelith.md   source + generated render
```

**Not created by this plan** (each has an owner that creates it):

| Path | Created by | When |
|:---|:---|:---|
| `.agents/constitution/**` | `/axb-constitution` | before round 001 |
| `specs/plans/001-<slug>/` | `/axb-specify` | round 001 |
| `specs/truth/**` (`techstack.md`, `features/cli/<module>/…`) | the owning skills | round 001 |
| `Cargo.toml`, `src/`, `tests/`, `Makefile` | round 001's setup tasks | round 001 |
| `docs/archives/status/`, `docs/archives/messages/` | the first retention move | when a budget is reached |

### 4.2 What each file says

1. **`.gitignore`** — the SOP's block (secrets, shell history, caches, editors) plus `/target/`.
2. **`README.md`** — replaces the boilerplate.
   - Mission: trellis is the long-lived process around `tellme` turns — it owns the terminal as the conversation screen,
     takes every prompt for one workspace, and starts one `tellme` turn at a time. Pointer to issue #216.
   - Layout tree, as in 4.1 plus the paths the skills will add.
   - **Governance:** `SOP-Setup-New-Repository.md v1.12 @ 65dff7b`, and the *deliberate differences* (4.3).
   - **How product work is done:** AixBDD rounds with the `axb-*` skills (from `aixbdd-en`); one package per round in
     `specs/plans/NNN-<slug>/`, frozen after delivery; truth in `specs/truth/`, changed only by its owning skill; one AI
     usually takes both roles in a round and switches back to the PM step to change `spec.md`.
   - **Branches:** `main` plus `NNN-<slug>` per round; a round ends in a pull request to `main`; **only the operator
     merges**; an agent stops at "PR open". Governance and docs-only commits go straight to `main`.
   - **Plan threshold:** a product round → its package in `specs/plans/`; a change to a rule, gate, probe, decision or
     pillar → a dated plan in `docs/plans/`; a trivial repair → neither, with the operator's go-ahead and a summary line.
   - **Public records rule** (4.4) and the retention budgets (the SOP's defaults: `STATUS.md` 16,000 bytes,
     `MESSAGES.md` 24,000 bytes, the three most recent sessions kept).
   - **Domain model's authority:** canonical vocabulary until `specs/truth/` exists; from then on descriptive and
     subordinate to truth, updated in the same change when they differ.
   - No licence statement — the operator has decided nothing about a licence.
3. **`SESSION-BOOTSTRAP.md`** — for any agent (a tellme agent, Claude Code, another).
   - Metadata: the repository's domain (a Rust terminal program built against the `tellme` command line), the timezone.
   - **Read 1** the date, timezone-qualified. **Read 2** `README.md`. **Read 3** host and tools — OS, architecture,
     `rustc`, `cargo`, `clippy`, `rustfmt`, `tellme`, `modelith`, `uv`, `gh`, `git`; a missing optional tool is 🟠.
     **Read 4** `STATUS.md`, the branch, `BASE`, the tree state, commits since the last closeout. **Read 5** the last
     five session sections. **Read 6** the rendered domain model.
   - Rules: explain before execute; zero unprompted mutations; local destructive actions gated; the public-records
     rule; no vibe coding — product behaviour changes only through a round; a delivered package is frozen; truth is
     changed only by its owner; an agent never merges and never pushes a round's code to `main`.
   - *Contextual reads — on demand*: issue #216; the `tellme` repository; `aixbdd-en`; the plan packages.
   - The acceptance test's readings (the SOP wants them here, not in `STATUS.md`).
4. **`SESSION-CLOSEOUT.md`** — the boundary of what "close out" authorises; step 0 (read-only · mutating ·
   preexisting); the seven items in the v1.10 order (gates after staging); session numbering measured from the files;
   the scan of 4.4; the markdown checks; the `modelith` gate; the retention gate and the `READS` total; the handoff as a
   runnable check. From round 001 on it also runs `make check`; until a `Makefile` exists that gate reads *not run (no
   Makefile yet)*, never clean.
5. **`STATUS.md`** — header; focus; the queue (rows named *task*; statuses `OPEN` · `next` · `DONE` · `REJECTED`, the
   legend in prose); decisions locked `D1`… — the six above and the product decisions of issue #216, one line each;
   the tool inventory with a *Source* column; known unknowns (the open questions of issue #216: the wake prompt's
   wording, limits, work that reports many times, sub-agents, cost, the screen's form, safety; plus: how a screen is
   tested when the executable specs see only standard output, exit code and files; how Claude sessions load the
   `axb-*` skills).
   - Queue at bootstrap: `T1` 🔵 next — *write the constitution (`/axb-constitution`)*; `T2` OPEN — *round 001: the
     conversation screen plus one background job that reports*.
6. **`docs/decisions/README.md`** — conventions taken from `tellme`: `NNNN-<kebab-slug>.md`, the header (Status, Date,
   Deciders, Supersedes, Related), sections (Context, Decision `D1…`, Alternatives, Consequences, Forward), an
   accepted ADR is immutable except its status line; an empty index table. This is the decision surface the
   constitution must name.
7. **`docs/domain-model/trellis.modelith.yaml`** and its render — the vocabulary of the design record: `Operator`,
   `Trellis` (the long-lived process), `ConversationScreen`, `MainWorkspace`, `Turn` (one whole `tellme` run — not
   `tellme`'s own per-model-call "Turn"), `Prompt`, `Report`, `WakePrompt`, `Job`, `Queue`, `StateFolder`; and the
   operator's rules as invariants: tellme is unchanged; one turn at a time; the operator's prompt never interrupts a
   turn and goes ahead of waiting reports; one report, one turn; closing the terminal ends the jobs, the state stays,
   nothing is re-run; a wake prompt says it is not user input. Lint with `--completeness error` to 0 errors and 0
   warnings; render; commit both files together.
8. **`docs/archives/session-summary/2026-12-24.md`** — `## S1 · mutating · <HH:MM CST> · bootstrap`: what was set up,
   the decisions, the commit subjects (not hashes), the gate readings, *"no inherited resume point"*, and the next
   session's starting point as a runnable check.
9. **`MESSAGES.md`** — the purpose of the file, an empty findings index, and one `SOP feedback` entry if executing the
   SOP turns up a defect (none found so far).

### 4.3 Deliberate differences from the SOP (to be listed in `README.md`)

| Difference | Why |
|:---|:---|
| A product round is planned in `specs/plans/NNN-<slug>/` (the AixBDD package), not in `docs/plans/`; `docs/plans/` holds governance changes only | the operator's decision S1; the package is the fuller plan and is what the skills read |
| `docs/decisions/` (ADRs) is carried from day one, beside the *Decisions Locked* ledger in `STATUS.md` | the AixBDD constitution must name a decision surface; the ledger keeps the one-line rule, an ADR the reasoning |
| No host profile files keyed by host name; the bootstrap prints OS, architecture and tool versions every session, and records name no host | the public-records rule S5 |
| A sixth mandatory read: the rendered domain model | the operator's decision S2; counted in the closeout's `READS` total |

### 4.4 The public-records rule and its scan

- **Rule:** no record in this repository names a machine, a cloud project, an internal domain, a person or an e-mail
  address. The operator is "the operator"; machines are "the Linux workstation" and "the Mac". The operator's
  decisions are quoted in their own words.
- **Scan** (closeout item 5, over the added lines of `BASE..HEAD` plus staged, **counts only**): the SOP's five secret
  shapes, plus this repository's own shapes — an e-mail address, and the private names kept as patterns in a file
  **outside the repository** on each workstation (so the patterns themselves are not published). Each shape has a
  positive control. A missing pattern file reads 🟠 *not run*, never clean.

### 4.5 Commit sequence (the SOP's order; each its own commit, on `main`)

1. `chore: add .gitignore`
2. `docs: add setup-and-onboarding plan`
3. `docs: add SESSION-BOOTSTRAP.md`
4. `docs: add SESSION-CLOSEOUT.md`
5. `docs: rewrite README.md`
6. `docs: add STATUS.md`
7. `docs: add ADR index (docs/decisions)`
8. `docs: add domain model (docs/domain-model)`
9. `docs: add initial session summary`
10. `docs: add MESSAGES.md for team communication and rulings`
11. `docs: record bootstrap acceptance readings` — only if the test's readings change a file

Then push, and run the acceptance test.

## 5. Verification Strategy

- The SOP's **Bootstrap Acceptance Test**, run after the push: 6 pillars present / 0 missing; `## main...origin/main`
  with no file lines; `0	0` ahead/behind; exactly 1 queue row marked 🔵; ≥ 1 plan; ≥ 1 summary; no plan without a
  `Date:` header. Both positive controls for the marker probe (a second marked row reads 2; a marker inside a fence
  does not count) and the one for the `Date:` check.
- `modelith lint --completeness error` → `0 error(s), 0 warning(s)`; `modelith render --check` clean.
- The closeout's scan over the whole bootstrap: the number of added lines scanned, a count per shape, each positive
  control reading 1.
- Markdown: every relative link resolves from its own file's directory; fences balance (the indent-tolerant count is
  even) in every file written.
- Each of the six session files' commands is run once as written, so no step in them is untested prose.

## 6. Post-Execution Documentation Sync

- This plan's status becomes ✅ COMPLETED with the readings of §5 appended (append-only).
- `STATUS.md` links this plan and the S1 summary.
- Outside this repository, only at the operator's word: a comment on `gosharplite/tellme` issue #216 saying the
  repository exists and where the design record continues.

## 7. Rollback

Base: `11470a6` (*Initial commit*, the boilerplate). Nothing outside the repository is touched, so rollback is git only.

```bash
git revert --no-edit 11470a6..HEAD     # keeps history; a public branch is not rewritten
git push
```

The Rust toolchain installed under decision S6 is outside this plan; `rustup self uninstall` removes it.

## 8. Commit / Summary

Commit messages as in 4.5. The final report: the acceptance test's readings line by line, the scan's counts, the
`modelith` readings, the list of commits by subject, and the starting point for the next session — task `T1`, with
the check that shows it is still the one marked 🔵.

## 9. Execution record [COMPLETED] — 2026-12-24, session S1

Appended after execution; the sections above are as approved.

- **Commits**: the ten of §4.5 in that order, then this one (`docs: record bootstrap acceptance readings`). Hashes:
  `git log --oneline 11470a6..HEAD`.
- **Verification (§5)**: every reading is in the S1 section of
  [docs/archives/session-summary/2026-12-24.md](../archives/session-summary/2026-12-24.md), *Gate readings* — the
  acceptance test 🟢 with all four positive controls, the scan at 0 over 1306 added lines, `modelith` at
  `0 error(s), 0 warning(s)`, 20 relative links with 0 broken.
- **Differences from the plan as approved**:
  1. §4.4 did not say where the private-name pattern file lives. It is
     `${TRELLIS_PRIVATE_NAMES:-$HOME/.local/share/trellis/private-names}`; the user's configuration folder was not
     writable on the Linux workstation.
  2. §4.2 item 9 expected no SOP feedback; one was found and parked (F1 in `MESSAGES.md`).
  3. The domain model has 15 invariants; two (`prompt-has-one-source`, `report-from-own-job`) were added so that the
     completeness lint reads 0 warnings.
  4. The e-mail shape of the scan leaves out the git remote's user (`git` at the hosting site), which is not a
     person's address.
- **Not done, by the plan**: §6's comment on `gosharplite/tellme` issue #216 — it waits for the operator's word.
- **Each session file's command blocks were run once as written** (§5): the bootstrap's 5 and the closeout's 8, all
  exit 0. One repair came out of it: the bootstrap's Read 3 reported the Rust tools absent in a non-interactive
  shell, so the block now sources the toolchain's environment file itself. The closeout's "locate a hit" block
  printed nothing, as it should with every count at 0.


- **§6, done afterwards [COMPLETED] — 2026-12-24 10:19 CST**, at the operator's word ("Yes, add the comment to #216"): a comment
  on `gosharplite/tellme` issue #216 says that this repository exists, how it will be built, and that the design
  record continues here. Nothing in the `tellme` repository's files changed.
