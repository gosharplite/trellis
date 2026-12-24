# System Analysis Plan

## Project Structure

### Document Structure (this feature)

```text
specs/plans/004-the-prompt-on-standard-input/
├── spec.md
├── checklists/requirements.md
├── truth-delta.md
├── features/acceptance/*.feature
├── ui/ui-plan.md
├── ui/screens/*.txt
├── research.md
├── plan.md
└── tasks.md
```

**Truth this feature maintains**: `specs/truth/techstack.md`, two rows (`/axb-technical-research`); `specs/truth/features/cli/conversation/sending-a-prompt.feature` and rows of `specs/truth/features/cli/conversation/dsl.md` and `specs/truth/features/cli/jobs/` (`/axb-dsl-refine`). `specs/truth/data/` is not touched: nothing is kept differently.

### Source Structure (repository root)

```text
src/
├── process.rs         # `start_turn`: `tellme -r`, the prompt written to standard input by a thread; the limit
├── app.rs             # Enter: a prompt over the limit is not taken from the input line; the notice
├── input.rs           # the size of the text in bytes
└── wake.rs            # a comment only: why a command is shortened
tests/
├── bdd/steps_conversation.rs   # a long paste, the edge of the limit, the command line of a turn
├── bdd/steps_jobs.rs           # the command line of a report's turn
├── bdd/harness.rs              # a text of a given length; the command line of a run
└── support/tellme              # takes `tellme -r` and standard input
README.md              # the limit of a prompt
```

**Structure Decision**: unchanged — one crate, one binary. The limit lives beside `start_turn`, because it is a fact about how a turn is started.

## Analysis Process Planning

### System Interface Inventory

This requirement's inventory finds `2` system interfaces.

1. `Conversation screen`
   - Endpoint type: CLI interactive TUI
   - Main interfaces: the notice for a prompt that is too long; the input line keeping the text
   - Requirement basis: FR-004 to FR-006; EC-005
   - Delegation: Taken over by: the PM's `ui/ui-plan.md` and `ui/screens/*.txt`, reviewed only
2. `Command line, turns and jobs`
   - Endpoint type: CLI
   - Main interfaces: how a turn is started and given its prompt; what the list of processes shows
   - Requirement basis: FR-001 to FR-003, FR-007, FR-008; EC-001 to EC-004
   - Delegation: Taken over by: `/axb-dsl-refine`

The kept state, the third interface of round 001, is not part of this requirement.

### Analysis Process Arrangement

#### Wave 1

- Parallel analysis interfaces:
  - `Conversation screen`
- Analysis focus:
  - can the notice be shown with what the screen has, and does the input line keep a text of a million characters usable
- Arrangement rationale: the steps of Wave 2 assert on the notice.
- Delegation order:
  - 1. Review the UI plan

#### Wave 2

- Parallel analysis interfaces:
  - `Command line, turns and jobs`
- Analysis focus:
  - the acceptance journeys as atomic rules with one act each, in the modules `conversation` and `jobs`
- Arrangement rationale: it needs the wording of the notice fixed in Wave 1.
- Delegation order:
  - 1. Hand off to `/axb-dsl-refine`

### Review of the UI plan

Implementable as drawn: the notice is an ordinary notice of the screen, and the input line already shows the part of a long text around the cursor. One limit, accepted: a notice is one line of the conversation and is wrapped by the terminal when the window is narrow.

`/axb-api-plan` is skipped: there is no API surface. `/axb-data-plan` is skipped: nothing is kept differently.
