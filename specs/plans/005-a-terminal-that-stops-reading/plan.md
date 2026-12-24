# System Analysis Plan

## Project Structure

### Document Structure (this feature)

```text
specs/plans/005-a-terminal-that-stops-reading/
├── spec.md
├── checklists/requirements.md
├── truth-delta.md
├── features/acceptance/*.feature
├── research.md
├── plan.md
└── tasks.md
```

There is no `ui/`: with a terminal that reads, nothing is shown differently, and nothing new is shown at all. `/axb-ui-plan` was not run.

**Truth this feature maintains**: `specs/truth/techstack.md`, one row (`/axb-technical-research`); three features and six DSL rows under `specs/truth/features/cli/` (`/axb-dsl-refine`). `specs/truth/data/` is not touched.

### Source Structure (repository root)

```text
src/
├── process.rs         # the readers of a turn say when they wait for room; the timer for a turn's last output
├── screen.rs          # a thread of its own writes; `write_then`; the end waits 2 seconds
└── app.rs             # a line makes room when the terminal has taken it: the event `Shown`
tests/
├── bdd/harness.rs              # a terminal that stops reading; more of what scrolled away is kept
├── bdd/steps_shared.rs         # a turn whose progress the terminal does not read
├── bdd/steps_conversation.rs   # a reply of many lines; the screen holds all of them
├── bdd/steps_lifecycle.rs      # trellis is told to end
└── support/turns/              # two more scripts for the unit tests
```

**Structure Decision**: unchanged — one crate, one binary. The writing thread belongs to the screen, so that nothing outside `src/screen.rs` writes to the terminal, as before.

## Analysis Process Planning

### System Interface Inventory

This requirement's inventory finds `2` system interfaces.

1. `Conversation screen`
   - Endpoint type: CLI interactive TUI
   - Main interfaces: when a line of a turn counts as shown; what trellis does while the terminal takes nothing
   - Requirement basis: FR-001, FR-006, FR-007, FR-008; EC-002, EC-003
   - Delegation: Taken over by: review only — there is no new `ui/**`; the screens of round 001 stand
2. `Command line, turns and jobs`
   - Endpoint type: CLI
   - Main interfaces: when a turn has ended; `trellis bg` and the end of trellis while the terminal does not read
   - Requirement basis: FR-001 to FR-005; EC-001, EC-004
   - Delegation: Taken over by: `/axb-dsl-refine`

The kept state is not part of this requirement.

### Analysis Process Arrangement

#### Wave 1

- Parallel analysis interfaces:
  - `Conversation screen`
  - `Command line, turns and jobs`
- Analysis focus:
  - `Conversation screen`: do the screens of round 001 stay true, byte for byte, when a thread writes them
  - `Command line, turns and jobs`: the acceptance journeys as atomic rules with one act each, in the modules `conversation`, `jobs` and `lifecycle`
- Arrangement rationale: neither needs the other's result.
- Delegation order:
  - 1. Review the screens of round 001
  - 2. Hand off to `/axb-dsl-refine`

### Review of the screens

They stay as drawn. The loop still makes the bytes, in the order of its events; one thread writes them, one piece after the other. Every scenario of rounds 001 and 004 reads the same screens as before and stays green.

`/axb-api-plan` is skipped: there is no API surface. `/axb-data-plan` is skipped: nothing is kept differently.
