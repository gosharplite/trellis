# `research.md` rules

Applies To: `specs/plans/NNN-<slug>/research.md`, written by `/axb-technical-research`.

## Rule 1 - What tellme does is measured, not remembered

- Level: `MUST`
- A statement about how `tellme` behaves comes from a real run. It gives the command, the observed result and the
  `tellme` version or commit.

### Good Example

```md
Exit code after a failed turn: ran `<command>` at commit `<hash>`, observed `<code>`.
```

### Bad Example

```md
tellme should exit with a non-zero code when a turn fails.
```
