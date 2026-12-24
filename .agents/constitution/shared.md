# Shared rules

Applies To: every artifact of every `axb-*` skill in this repository.

## Rule 1 - Artifacts are written in English

- Level: `MUST`
- The project language is English: descriptive text, Gherkin sentences, feature file names and parameter names.
- The operator's own words may be quoted in the language they used.

### Good Example

```md
The operator's prompt goes ahead of waiting reports.
```

### Bad Example

```md
操作者的提示優先於等待中的回報。
```

## Rule 2 - A claim without a witness is never promoted to truth (Claim→Witness Obligation)

- Level: `MUST`
- Every normative claim (FR, NFR, SC, EC) and every guarantee about behaviour has an executable witness that can
  prove it false: a Gherkin scenario when the behaviour is observable, a `[WITNESS]` unit or fault-injection test when
  it is not.
- **The decision surface of this project is `docs/decisions/NNNN-<slug>.md`.** A claim that review confirms cannot be
  witnessed automatically is an architecture decision. It is recorded there with its rationale, the approval of the
  witness exemption and the anti-laundering review, and it counts only when the operator has accepted the ADR.
- A claim that is neither witnessed nor recorded there does not appear anywhere in `specs/truth/**`.

### Good Example

```md
"At most one turn runs at a time" — witnessed by a scenario in which a second prompt arrives during a turn.
```

### Bad Example

```md
techstack.md: "The queue never loses a prompt." (no test, no ADR)
```

## Rule 3 - Use the domain model's names and keep its invariants

- Level: `MUST`
- Until `specs/truth/` exists, `docs/domain-model/trellis.modelith.md` is the canonical vocabulary. From then on
  truth takes precedence; when the two differ, one is updated in the same change.
- An artifact that needs a new concept, or that would break an invariant, stops for the operator's decision.

### Good Example

```md
When a Job ends, its Report is delivered as a WakePrompt.
```

### Bad Example

```md
When a background task finishes, its notification is sent as a system message.
```

## Rule 4 - No private name in any artifact

- Level: `MUST`
- This repository is public. No artifact names a machine, a cloud project, an internal domain, a person or an e-mail
  address. The person is "the operator"; machines are "the Linux workstation" and "the Mac".

### Good Example

```md
Measured on the Linux workstation.
```

### Bad Example

```md
Measured on build-01.corp.example.
```

## Rule 5 - Truth has owners, and a delivered package is frozen

- Level: `MUST`
- `specs/truth/**` is changed only by the skill that owns the part, never by hand and never by another skill.
- A package in `specs/plans/` is not changed after its delivery. A later change is a new round.

### Good Example

```md
Round 002 changes the queue's order: new package `specs/plans/002-<slug>/`; the owning skill updates truth.
```

### Bad Example

```md
Round 002 edits `specs/plans/001-<slug>/spec.md` so that it matches the new order.
```
