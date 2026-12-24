# `spec.md` rules

Applies To: `specs/plans/NNN-<slug>/spec.md`, written by `/axb-specify`.

## Rule 1 - Only the PM step changes the spec

- Level: `MUST`
- One AI usually takes both roles, PM and RD, in turn. When it finds a problem in the spec during an RD step, it goes
  back to the PM step and changes the spec there. An RD step never edits `spec.md`.

### Good Example

```md
Research shows that FR-003 cannot hold → stop, return to the PM step, change FR-003 there, continue.
```

### Bad Example

```md
While implementing, FR-003 is reworded so that it matches the code.
```
