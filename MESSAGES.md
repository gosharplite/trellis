# trellis — Messages

The running log of this repository: the operator's rulings and clarifications, notes that do not warrant a plan,
**parked findings** (things a session noticed but was not asked to fix) and **SOP feedback** (a defect in the SOP
found by following it). Append-only; the public-records rule of [README.md](README.md) applies to every entry.

- A finding is numbered `F<n>` and carries the command that produced it and a status: `open` · `closed in S<n>` ·
  `accepted in S<n>` (known, by design, not to be fixed — it takes the operator's ruling, quoted in the entry).
- A closed finding is annotated, never deleted. An open or accepted finding never leaves the index.
- Retention: this file keeps the index and the sections of the three most recent sessions that wrote to it; older
  sections move, verbatim, to `docs/archives/messages/<YYYY-MM>.md`.

## Findings index

| # | Finding | Status | Body |
|:---|:---|:---|:---|
| F1 | SOP feedback — host profile files keyed by host name cannot be kept in a public repository | open | S1, below |

## S1 · 2026-12-24

### F1 · SOP feedback — host profiles keyed by host name in a public repository

`SOP-Setup-New-Repository.md` v1.12, Step 2, asks a repository that runs on more than one machine to give each host
a profile file `docs/reference/hosts/<name>.md`, matched by a hostname pattern, and to record the hostname in the
bootstrap's metadata. This repository is public, and its operator ruled that no record names a machine. Following
the step as written would publish host names.

- **What this repository does instead:** the bootstrap prints OS, architecture and tool versions every session
  (Read 3) and writes no host name anywhere; the tooling table in `STATUS.md` attributes a measurement to "the Linux
  workstation" or "the Mac".
- **Reproduction:** read Step 2, item 1 (*Host identity is part of the metadata*) with a repository whose remote is
  public and whose records must not name machines; the step has no variant for it.
- **Suggested wording for the SOP:** a note that a public repository may attribute measurements to a role name it
  defines in its `README.md` ("the Linux workstation") in place of a hostname pattern.
- Status: `open` — for the SOP's maintainer to collect.
