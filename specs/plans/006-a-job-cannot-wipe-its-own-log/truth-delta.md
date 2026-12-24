# Truth Delta: 006-a-job-cannot-wipe-its-own-log

**Plan Package**: `specs/plans/006-a-job-cannot-wipe-its-own-log`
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
| MODIFY | `specs/truth/techstack.md` -> `Terminal program (cli)` | One row added: a job's output goes through a pipe; the running program started once more per job, in a session of its own, copies it into the log; what could not be written is marked beside the log. | Decisions 1, 2, 3, 7 and 8 of `research.md`; FR-001, FR-003, FR-004, FR-007, FR-008. |
| MODIFY | `specs/truth/techstack.md` -> `Testing & Verification`, the row *Helper of the stand-ins* | The helper can also cut its standard output to nothing. | Decision 6. |

## /axb-api-plan

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| NOOP | `specs/truth/contracts/` -> (whole scope) | Not applicable this round: no API surface. | One terminal program; `/axb-api-plan` skipped by analysis decision. |

## /axb-data-plan

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| NOOP | `specs/truth/data/data-model.dbml` -> (whole scope) | Not applicable this round: nothing is kept differently. | The log is the same file in the same place, written by another hand; `/axb-data-plan` skipped by analysis decision. |

## /axb-dsl-refine

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| MODIFY | `specs/truth/features/cli/jobs/reporting-a-job.feature` -> `Feature: Reporting a job` | Two rules added: a job cannot wipe its own output (three examples of an outline, and one more); the output of a job reaches its file also after trellis was killed. | FR-001 to FR-004; SC-001, SC-002. |
| MODIFY | `specs/truth/features/cli/jobs/starting-a-job.feature` -> `Feature: Starting a job` | One rule added: a job can be started also after the program was replaced. | FR-008. |
| ADD | `specs/truth/features/cli/jobs/dsl.md` -> `Given: the file of the program was replaced by a new one while the conversation is open` | The row of that example. | Every step of the features has exactly one row. |
| MODIFY | `specs/truth/features/cli/lifecycle/ending-trellis.feature` -> `Feature: Ending trellis` | One rule added: what a job writes while it is being ended is in its file. | FR-005. |
| ADD | `specs/truth/features/cli/jobs/dsl.md` -> `When: job {number} prints two lines, writes "{text}" with "{how}", prints a last line and ends`; `When: job {number} prints two lines, cuts its standard output to nothing, prints a last line and ends`; `When: trellis is killed, and after that job {number} prints "{first}", waits a second, prints "{second}" and ends`; `Then: the report holds exactly these lines of output, and so does its file:`; `Then: nothing is left that copies the output of job {number}` | The five rows of the new examples. | Every step of the features has exactly one row. |
| ADD | `specs/truth/features/cli/lifecycle/dsl.md` -> `Given: job {number} is running and will print "{words}" when it is asked to end` | The row of the new example. | Every step of the features has exactly one row. |
| ADD | `specs/truth/features/cli/dsl.md` -> `Then: the output file of job {number} holds exactly these lines:` | A shared row: the modules `jobs` and `lifecycle` both use it. | FR-003, FR-005. |
| NOOP | `specs/truth/features/cli/conversation/`, `queue/` and every other row and feature -> (whole scope) | Inspected, nothing needed: no step there reads a job's output other than through its report, which holds the same as before for a job that leaves its output alone. | EC-001 to EC-003 are scenarios of round 001, unchanged. |
