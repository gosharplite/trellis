# Truth Delta: 002-make-check-passes-on-macos

**Plan Package**: `specs/plans/002-make-check-passes-on-macos`
**Truth Root**: `specs/truth`

<!--
  Every section needs at least one row; no row may be left as its placeholder at delivery.
  A `NOOP` row's `Reason` must say which situation applies: "inspected, nothing needed" (the owner
  read its scope and found it sufficient) or "not applicable, by analysis decision" (no planner or
  owner applied this round, e.g. a plain CLI has no API surface, so axb-system-analysis skipped
  axb-api-plan and records that here on the owner's behalf).
-->

## /axb-technical-research

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| MODIFY | `specs/truth/techstack.md` -> `Testing & Verification` | Four rows added: the stand-in job script; the shell of the stand-ins (`bash` 3.2 on macOS, 5 on Linux); the helper of the stand-ins (the test program itself); the systems of the gate (macOS and Linux). | Decisions 2, 3 and 7 of `research.md`; FR-001, FR-002. |

## /axb-api-plan

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| NOOP | `specs/truth/contracts/` -> (whole scope) | Not applicable this round: no API surface. | One terminal program; `/axb-api-plan` skipped by analysis decision. |

## /axb-data-plan

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| NOOP | `specs/truth/data/data-model.dbml` -> (whole scope) | Not applicable this round: nothing is kept differently. | Only checks change; `/axb-data-plan` skipped by analysis decision. |

## /axb-dsl-refine

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| MODIFY | `specs/truth/features/cli/jobs/dsl.md` -> `When: the agent, in the folder "{folder}" with "{name}" set to "{value}", puts a command in the background that prints both` | The command prints the resolved path of the working folder. | FR-003, EC-003; Decision 6 of `research.md`. |
| MODIFY | `specs/truth/features/cli/jobs/dsl.md` -> `Then: the output of job {number} names the folder "{folder}" and "{value}"` | The path that must be in the file is the resolved one, with no symbolic link in it. | FR-003, EC-003; Decision 6. |
| MODIFY | `specs/truth/features/cli/jobs/dsl.md` -> `Then: the agent gets the number {number} within {seconds} second, while the job is still running` | The time must have been measured: more than 0, and less than the limit. | FR-005, FR-006, EC-005; Decision 7. |
| NOOP | `specs/truth/features/cli/**/*.feature` -> all 8 features | Inspected, nothing needed: no `Rule`, `Example` or step sentence changes. | FR-008: the round changes how four checks are carried out, not what they claim. |
| MODIFY | `specs/truth/features/cli/conversation/dsl.md` -> `Then: the turn ends although the process is still there` | The process must also lead a session of its own. | FR-002, EC-001; the Given row has said "in a session of its own" since round 001, and nothing checked it (the review of pull request #5). |
| NOOP | `specs/truth/features/cli/dsl.md`, `queue/dsl.md`, `lifecycle/dsl.md`, and the other rows of `conversation/dsl.md` -> all rows | Inspected, nothing needed: the rows of the two other repaired checks already say what the repaired steps do (the lines printed; the stand-in's record). | Decisions 4 and 5 change the means, not the meaning of a row. |
