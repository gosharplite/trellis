# trellis — Session Closeout

> **For an AI agent ending a session in this repository.** Run it at the end of every session, including one that
> changed nothing. Never close on a red gate or with uncommitted work.

**What "close out" authorises.** The operator's instruction to close out covers the routine items below — updating
`STATUS.md`, appending to `MESSAGES.md`, verbatim retention moves, writing the session section, staging by name,
committing and pushing to `main` — without a separate plan. It does **not** cover a `preexisting` file, a budget
raise, a new retention ruling, an edit to an append-only record, merging a round's pull request, or any change outside
this repository. Those stop for the operator.

## Step 0 — which kind of session was this?

```bash
BASE="${BASE:?set BASE to the commit this session started from}"    # recorded at bootstrap, Read 4
git status -s                           # uncommitted or untracked files?
git log --oneline "$BASE"..HEAD         # commits made by this session?
```

| Readings | Disposition | What the closeout does |
|:---|:---|:---|
| Tree clean, `BASE..HEAD` empty, no other repository written to | **`read-only`** | The read-only branch below |
| This session's own uncommitted work, or ≥ 1 commit in range, or a change in another repository | **`mutating`** | The full sequence; items 1, 5 and 6 cover every repository the session wrote to |
| Files this session did not write | **`preexisting`** | **Stop.** List them, stage nothing, ask the operator: delete · ignore · carry. Then classify the rest |

## The seven items

1. **Review the working tree** — `git status -s` and `git diff --stat`, in every repository the session wrote to.
2. **Update [STATUS.md](STATUS.md)** — the date from `TZ=Asia/Taipei date +"%Y-%m-%d"`, decisions locked, the queue
   (at most one row marked 🔵), the handoff. Then the retention gate below.
3. **Write the session section** in `docs/archives/session-summary/<YYYY-MM-DD>.md` (append if the file exists):
   `## S<n> · <disposition> · <HH:MM CST> · <title>` — what was done, the operator's decisions in their words, commits
   by **subject** (a summary cannot contain its own hash), one line for the gate readings of item 5, and **Next**: the
   starting point of the next session as a runnable check with its expected result.
4. **Reconcile** `STATUS.md` with the section: no divergence.
5. **Stage by name, then the gates** (below). Never `git add -A`.
6. **Commit and push.** Conventional commit messages. Every repository written to ends clean and level with its
   remote: `git status -sb` shows no file lines; `git rev-list --left-right --count origin/main...HEAD` prints `0	0`.
7. **Handoff** — name the branch, what was completed, and the next session's starting point as the runnable check.

### The `read-only` branch

| Item | In a `read-only` session |
|:---|:---|
| 1 | Run it; report the empty tree as a fact about the session |
| 2 | **Do not touch `STATUS.md`** |
| 3 | Still required: a section stating the disposition, the gate readings, and *"no queue row moved, no decision locked, no `STATUS.md` edit"* |
| 4 | Check that `STATUS.md` still names the previous session |
| 5 | Stage the summary — and `MESSAGES.md` if a finding was parked — by name; run the gates |
| 6 | Commit those files only |
| 7 | The starting point is unchanged; say so |

### Session numbers are measured

```bash
ids=$(grep -ohE '^## S[0-9]+' docs/archives/session-summary/*.md 2>/dev/null | grep -oE '[0-9]+' | sort -n)
last=$(printf '%s\n' "$ids" | tail -1)
echo "last=S${last:-0} distinct=$(printf '%s\n' "$ids" | sort -u | grep -c .) next=S$(( ${last:-0} + 1 ))"
# expect: distinct == last (no gap, no duplicate)
```

- Commits that arrived without a closeout: do not write a backdated section. Open the next section with a one-line
  *continuity note* naming them.
- A second closeout in the same conversation: never extend the closed section. Set `BASE` to the previous closeout's
  commit and open `S<n+1>`.

## Item 5 — the gates

Run **after** staging, so the closeout's own files are scanned too.

### 5a. Secrets and private names — counts only, never the matched text

```bash
BASE="${BASE:?set BASE to the commit this session started from}"
# In a repository with no commit before the session: BASE=$(git hash-object -t tree /dev/null)
added=$( { git diff "$BASE" HEAD; git diff --cached; } | grep '^+' | grep -v '^+++')
echo "added lines scanned: $(printf '%s\n' "$added" | grep -c .)"    # 0 => nothing was scanned, not "clean"

n() { printf '%s\n' "$added" | grep -cE -e "$1"; }
echo "private-key=$(n '-----BEGIN [A-Z ]*PRIVATE KEY-----') jwt=$(n 'eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}') github=$(n 'ghp_[A-Za-z0-9]{36}') aws=$(n 'AKIA[0-9A-Z]{16}') sk=$(n 'sk-[A-Za-z0-9_-]{20,}')"
printf '+key: AKIA%s\n' "ABCDEFGHIJKLMNOP" | grep -cE -e 'AKIA[0-9A-Z]{16}'      # positive control, expect: 1

# E-mail addresses, other than the git remote's user:
echo "email=$(printf '%s\n' "$added" | grep -oE '[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+\.[A-Za-z]{2,}' | grep -vcE '^git@github\.com$')"
printf '+mail a.b%sexample.org\n' '@' | grep -cE '[A-Za-z0-9._%+-]+@[A-Za-z0-9-]+\.[A-Za-z]{2,}'   # positive control, expect: 1

# Private names: patterns kept OUTSIDE the repository, one extended regular expression per line, the first line a
# plain word. They are not in this file because writing them here would publish them.
PN="${TRELLIS_PRIVATE_NAMES:-$HOME/.local/share/trellis/private-names}"
if [ -s "$PN" ]; then
  echo "private-names=$(printf '%s\n' "$added" | grep -ciE -f "$PN") over $(grep -c . "$PN") pattern(s)"
  echo "private-names control: $(head -1 "$PN" | grep -ciE -f "$PN")"            # positive control, expect: 1
else
  echo "private-names: 🟠 NOT RUN (no pattern file on this workstation)"
fi
```

- Report it as *N added lines scanned over `BASE..HEAD` plus staged / a count per shape / each non-zero count
  classified*. A `0` in the first number is a verdict about the probe: with commits in range the range is wrong; with
  none, the session staged nothing — say exactly that.
- **A count that is not `0`**: locate it by file and line number only, then open that file. Do not print the line.

  ```bash
  SHAPE='AKIA[0-9A-Z]{16}'      # the shape whose count was not 0 — or use: grep -nciE -f "$PN"
  { git diff --name-only --diff-filter=ACMR "$BASE" HEAD; git diff --cached --name-only --diff-filter=ACMR; } | sort -u |
    while IFS= read -r p; do [ -f "$p" ] && grep -nE -e "$SHAPE" -- "$p" | cut -d: -f1 | sed "s|^|$p:|"; done
  ```

- A private name found in staged work is removed before the commit. One already pushed is told to the operator at
  once: the repository is public.
- `private-names: NOT RUN` is 🟠, reported as *not run* — never as clean.

### 5b. Markdown

For every `.md` file the session wrote: relative links resolve from the file's own directory, and fences balance.

```bash
for f in $( { git diff --name-only "$BASE" HEAD; git diff --cached --name-only; } | sort -u | grep '\.md$'); do
  [ -f "$f" ] && echo "$f fences=$(grep -cE '^[> ]*[`]{3}' "$f")"       # expect: an even number in every line
done
```

### 5c. The domain model

```bash
changed=$({ git diff --name-only "$BASE" HEAD -- docs/domain-model; git diff --cached --name-only -- docs/domain-model; } | grep -E '\.modelith\.(yaml|md)$' | sort -u)
if [ -z "$changed" ]; then
    echo "modelith gate: skipped (0 model files changed)"
else
    command -v modelith >/dev/null || { echo "modelith: ABSENT — 🔴 parity unverified"; exit 1; }
    modelith lint --completeness error docs/domain-model/*.modelith.yaml          # expect: 0 error(s), 0 warning(s)
    for m in docs/domain-model/*.modelith.yaml; do modelith render --check "$m" || exit 1; done
fi
```

### 5d. The code

```bash
if [ -f Makefile ]; then make check; else echo "code gate: NOT RUN (no Makefile yet — nothing is built)"; fi
```

From the round that adds a `Makefile`, `make check` (format, lint, tests) is a gate: a red result stops the closeout.

### 5e. Retention and the read set

Run at every `mutating` closeout, after `STATUS.md` is updated.

```bash
wc -c STATUS.md MESSAGES.md | head -2            # budgets: STATUS.md <= 16000 · MESSAGES.md <= 24000
echo "handoff blocks: $(grep -cE '^#{2,3} .*[Hh]andoff' STATUS.md)"                                        # expect: 1
echo "closed rows in the queue: $(awk '/^[> ]*[`]{3}/{f=!f;next} !f' STATUS.md | grep -cE '^\| *T[0-9]+ *\|.*\| *(DONE|REJECTED) *\|')"   # expect: 0
READS="SESSION-BOOTSTRAP.md README.md STATUS.md docs/domain-model/trellis.modelith.md"
wc -c $READS | tail -1                           # report beside the previous closeout's total
```

| Reading | Action |
|:---|:---|
| A file is over budget | Run the retention pass in this closeout: closed queue rows → `docs/archives/status/closed.md`; full decision text → `docs/archives/status/decisions.md`; older `MESSAGES.md` sections → `docs/archives/messages/<YYYY-MM>.md`. Moves are **verbatim**. Never truncate; never raise a budget to pass |
| More than one handoff block | Confirm the previous summary carries its starting point, then remove the old block |
| Closed rows in the queue | Move them to `docs/archives/status/closed.md` |

An archive file is created by its first move, not before. A decision's one-line rule never leaves `STATUS.md`; an
open or accepted finding never leaves the index in `MESSAGES.md`. `read-only` sessions do not run retention.

Then run the *Recurring acceptance readings* of [SESSION-BOOTSTRAP.md](SESSION-BOOTSTRAP.md).

## Rules for every gate

- A gate is measured, not asserted: every `0` says how many things were counted.
- A gate can say *not run*; *not run* is never reported as clean.
- Never turn a gate green by changing what it measures — a placeholder queue row, a raised budget.
- A surprising number, alarming or reassuring, is re-expressed with a second probe before it is recorded.
