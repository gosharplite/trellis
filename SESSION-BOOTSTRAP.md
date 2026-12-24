# trellis — Session Bootstrap

> **For an AI agent starting a session in this repository** — a tellme agent, Claude Code, or another. Do Reads 1–6 in
> order before accepting a task. End every session with [SESSION-CLOSEOUT.md](SESSION-CLOSEOUT.md).

## Repository & domain

| | |
|:---|:---|
| Repository | `gosharplite/trellis` on GitHub — **public** |
| Domain | An application repository: a Rust terminal program built against the `tellme` command line. Not infrastructure: no cluster, no cloud resource |
| Toolchain | `rustc`, `cargo`, `clippy`, `rustfmt` (stable, installed with `rustup`); `tellme`; `modelith`; `uv` + `python3` (the DSL audit script of `aixbdd-en`); `gh`, `git`, `make` |
| Timezone | `Asia/Taipei` — every date and time in a record is taken from the command in Read 1 |
| Method | AixBDD rounds with the `axb-*` skills of `aixbdd-en` ([README.md](README.md), *How product work is done*) |

## Mandatory first reads

**Read 1 — the date, timezone-qualified.** Never infer it from an earlier file or turn.

```bash
TZ=Asia/Taipei date +"%Y-%m-%d %H:%M:%S %Z"
```

**Read 2 — [README.md](README.md).**

**Read 3 — the host and its tools.** Measured every session; nothing about a host is written into a pillar file.

```bash
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"     # a non-interactive shell does not have cargo on its path
. /etc/os-release 2>/dev/null && echo "os: $PRETTY_NAME" || sw_vers
echo "arch: $(uname -m)"
for t in git gh make rustc cargo cargo-clippy rustfmt modelith uv python3; do
  command -v "$t" >/dev/null && echo "🟢 $t" || echo "🟠 $t absent"
done
rustc --version; cargo --version
T=$(command -v tellme || ls "$HOME/go/bin/tellme" 2>/dev/null); [ -n "$T" ] && echo "🟢 tellme" || echo "🟠 tellme absent"
```

An absent tool is 🟠, not 🔴: say so, and claim no build, lint or test this host cannot perform. No network probe is part of this read.

**Read 4 — [STATUS.md](STATUS.md), the branch, and where the session starts.**

```bash
git branch --show-current
BASE=$(git rev-parse --short HEAD); echo "BASE=$BASE"     # the closeout needs it and cannot reconstruct it
git status -s                                             # expect: empty
last=$(git log -1 --format=%h -- docs/archives/session-summary); echo "last closeout commit: ${last:-none}"
[ -n "$last" ] && git rev-list --count "$last"..HEAD      # expect: 0
```

- A non-empty `git status -s` is 🟠: those files predate the session. Name them to the operator before starting work.
- A non-zero count is 🟠: commits arrived without a closeout. List them (`git log --oneline "$last"..HEAD`) and name
  them to the operator; the closeout records them in a continuity note.
- Before the first write to another repository, record that repository's starting commit too.

**Read 5 — the last five session sections**, by count, not by calendar.

```bash
ls docs/archives/session-summary/*.md 2>/dev/null | sort | xargs grep -HnE '^## S[0-9]+' | tail -5
```

Read those sections. The starting point of the session is the *Next* check of the newest one.

**Read 6 — the domain model**, in its rendered form:
[docs/domain-model/trellis.modelith.md](docs/domain-model/trellis.modelith.md). Use its names when you talk and write.

## Rules

1. **Explain before execute.** Say what you will change and wait for the operator's go-ahead before modifying files
   or anything outside the repository. Read-only discovery is free.
2. **Local destructive actions are gated**: `rm -r`, `> file` over an existing file, `git reset --hard`, `git clean`,
   edits to a dotfile. Test a snippet in a scratch folder first; back up a dotfile before editing it.
3. **Public records rule** ([README.md](README.md)): no machine, cloud project, internal domain, person or e-mail
   address in anything written here — files, commit messages, pull requests, issues.
4. **No vibe coding.** Product behaviour changes only through an AixBDD round. A delivered package in `specs/plans/`
   is frozen. `specs/truth/**` is changed only by the skill that owns the part, never by hand.
5. **Plans.** A product round → its package in `specs/plans/`. A governance change → a dated plan in `docs/plans/`
   (`Date:` first line), approved before execution. The threshold is in [README.md](README.md).
6. **An agent never merges.** A round's work goes on its branch `NNN-<slug>` and ends at "pull request open". Only
   governance and docs-only commits go straight to `main`.
7. **Times from the clock**: any date or time in a record comes from Read 1's command or from `git log`.
8. **Stage by name.** Never `git add -A`.
9. **Keep the domain model current.** A change that touches a concept or one of the operator's rules updates
   `trellis.modelith.yaml` in the same commit: lint, render, commit both files together.
10. **A check must print its expected result.** Empty output is not a reading; a `0` says how many things were
    counted.

## Contextual reads — on demand

Skip this table unless the task calls for one of its rows.

| Read | When |
|:---|:---|
| [`gosharplite/tellme` issue #216](https://github.com/gosharplite/tellme/issues/216) — the design record and the first slice | Before specifying or planning a product round |
| The `tellme` repository — its command line, its history files, its test harness | When a task depends on how `tellme` behaves; check with a real run, not from memory |
| The `aixbdd-en` repository — the `axb-*` skills and their standards | When running a round's step |
| `specs/plans/NNN-<slug>/` — the package of a round | When working on, or reviewing, that round |
| `docs/decisions/` — the ADRs | When a decision's reasoning is needed |
| `docs/plans/` — governance plans | When changing a rule, gate or pillar |

## Recurring acceptance readings

Run when in doubt that the pillars are still consistent, and at every closeout.

```bash
PILLARS="SESSION-BOOTSTRAP.md SESSION-CLOSEOUT.md STATUS.md README.md MESSAGES.md .gitignore"
ok=0; bad=0
for f in $PILLARS; do [ -f "$f" ] && ok=$((ok+1)) || { echo "MISSING: $f"; bad=$((bad+1)); }; done
echo "pillars: $ok present / $bad missing"                        # expect: 6 present / 0 missing
awk '/^[> ]*[`]{3}/{f=!f;next} !f' STATUS.md | grep -cE "^\|.*\| *🔵"   # expect: 0 or 1 — never 2 or more
ls docs/plans/*.md | wc -l                                        # expect: >= 1
ls docs/archives/session-summary/*.md | wc -l                     # expect: >= 1
echo "plans without a Date header: $(grep -L '^Date:' docs/plans/*.md | wc -l)"    # expect: 0
```
