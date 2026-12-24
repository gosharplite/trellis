# Truth Delta: 007-a-log-that-cannot-be-written

**Plan Package**: `specs/plans/007-a-log-that-cannot-be-written`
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
| MODIFY | `specs/truth/techstack.md` -> `Terminal program (cli)`, the row *Output of a job* | Why something could not be written goes to trellis on the standard error of the copying process; the mark beside the log is for a later trellis. | Decision 3 of `research.md`; FR-003, FR-005. |
| MODIFY | `specs/truth/techstack.md` -> `Testing & Verification`, the row *Helper of the stand-ins* | The helper can also start a program under a limit on the size of files. | Decision 8. |

## /axb-api-plan

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| NOOP | `specs/truth/contracts/` -> (whole scope) | Not applicable this round: no API surface. | One terminal program; `/axb-api-plan` skipped by analysis decision. |

## /axb-data-plan

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| MODIFY | `specs/truth/data/data-model.dbml` -> `Table jobs`, the new field `incomplete` | What trellis was told about missing output is kept with the job. | FR-006; Decision 6 of `research.md`: a report can wait for the next start. A field more, left out when there is nothing to say: a state of an earlier trellis is read as before. |
| MODIFY | `specs/truth/data/data-model.dbml` -> `Project "trellis"`, the note on the StateFolder | The file `jobs/<number>.log.incomplete` is named, with what it holds and when it goes away. | FR-001, FR-004. The file exists since round 006 and was missing in the note; that it goes away with a new job is new. |

## /axb-dsl-refine

| Action | Truth Spec | Change Summary | Reason |
| --- | --- | --- | --- |
| MODIFY | `specs/truth/features/cli/jobs/reporting-a-job.feature` -> `Feature: Reporting a job` | Six rules added: a report says that output is missing, and why, when not all of it could be written (six examples); it does not say so when none is; the end of a job is told soon, also when its last output cannot be written and a process holds it open; a job is not held up when nobody copies its output any more; a report waits for the last output while nobody can add to it; output reaches its file also when its copying is asked to end. | FR-001, FR-003 to FR-007; EC-004 to EC-006; SC-002, SC-003. |
| ADD | `specs/truth/features/cli/jobs/dsl.md` -> `Given: a failed start has left the mark that output of job {number} is missing`; `Given: job {number} is running where no file can grow beyond {bytes} bytes`; `Given: no new file can be made beside the output file of job {number}`; `Given: job {number} has printed {count} lines, and trellis was killed and is open again`; `Given: job {number} has printed {count} lines while trellis was ending it, and trellis is open again` | The five states the new examples begin in. | Every step of the features has exactly one row. |
| ADD | `specs/truth/features/cli/jobs/dsl.md` -> `When: job {number} prints {count} lines, leaves a process behind and ends, while the copying of its output stands still`; `When: the copying of job {number}'s output is killed, and after that the job prints {count} lines and ends`; `When: the copying of job {number}'s output is asked to end, and after that the job prints "{text}" and ends`; `When: job {number} prints "{text}" and ends, and only a second later the copying of its output goes on` | The four new acts. | Every step of the features has exactly one row. |
| ADD | `specs/truth/features/cli/jobs/dsl.md` -> `Then: the report says that output is missing, because "{reason}"`; `Then: the report does not say that output is missing`; `Then: the report of job {number} comes within {seconds} seconds, while the process it left behind is still running` | The three new checks. | Every step of the features has exactly one row. |
| NOOP | `specs/truth/features/cli/` -> every other feature and row | Inspected, nothing needed: a job whose output can all be written is started, refused and reported as before. | FR-009, EC-002, EC-003 are scenarios of earlier rounds, unchanged. FR-002, FR-008 and EC-007 cannot be seen from outside at a reasonable cost; they go to `/axb-tasks` as `[WITNESS]` tasks. |
