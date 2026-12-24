# trellis — Constitution

The rules every AixBDD artifact of this repository obeys. It governs artifacts, not the steps of a skill: how a step
is carried out stays in the skill itself.

## I. Authority

- The constitution ranks above the local standards of an `axb-*` skill. Where the two differ, the constitution holds.
- The operator is the only one who approves a change to it. It is changed with `/axb-constitution`.

## II. Reading order

1. `CONSTITUTION.md` — this file
2. `shared.md` — the rules for every skill and every artifact
3. `skills/<current-skill>/<artifact>.md` — the rules for the one artifact being written

A more specific file may add to a rule of `shared.md`; it never weakens one.

## III. Directory

- One file per artifact, at `skills/<skill>/<artifact>.md`. A rule that serves one artifact lives there; a rule that
  several skills use lives in `shared.md`; this file holds neither.
- A file that a skill reads by name and that has no rule of its own says so in one line.
- `skills/axb-api-plan/openapi.md` does not exist: trellis has no web API planned. It is added when a round needs one.

## IV. Rule format

- A rule file opens with `Applies To`. Each rule has a heading `## Rule N - <the rule>`, a `- Level:` line, its text,
  a `### Good Example` and a `### Bad Example`.
- Levels: `MUST` — no deviation; `SHOULD` — deviation only with a written reason; `MAY` — optional.
