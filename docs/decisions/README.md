# Decisions (ADRs)

The **decision surface** of this repository: an architectural decision whose reasoning must outlive the session that
took it is recorded here as an ADR. The one-line rule of every decision in force stays in
[STATUS.md](../../STATUS.md), *Decisions Locked*; an ADR holds the context, the alternatives and the consequences.
The AixBDD constitution names this folder as the home of human decisions (for example an item accepted without a
witness).

## Conventions

- **File**: `NNNN-<kebab-slug>.md`, four digits, ascending, never reused. Title: `# ADR NNNN — <title>`.
- **Header**: `Status` (Proposed · Accepted · Superseded by NNNN · Rejected), `Date` (from the timezone-qualified
  clock), `Deciders`, `Supersedes`, `Related`.
- **Sections**: *Context* · *Decision* (numbered `D1 … Dn`) · *Alternatives considered* · *Consequences* ·
  *Forward (non-blocking)* — decisions deferred to a trigger; these are disclosures, not open work.
- **An accepted ADR is immutable**, except its `Status` line. A change comes through a new ADR that supersedes or
  amends it, and this index says so on both rows.
- **Who decides**: the operator. An agent may draft an ADR as *Proposed*; only the operator's word makes it
  *Accepted*.
- Every ADR file has a row in the index below, in the same commit.

## Index

| ADR | Title | Status | Date |
|:---|:---|:---|:---|
| [0001](0001-first-slice-choices.md) | How the first slice of trellis is built | Accepted | 2026-12-24 |
| [0002](0002-the-foundation-of-trellis.md) | What trellis is built on; trellis rests | Accepted | 2026-12-25 |
