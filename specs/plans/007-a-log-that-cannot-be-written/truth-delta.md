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
| {{DSL_REFINE_ACTION}} | `{{DSL_REFINE_TRUTH_SPEC}}` | {{DSL_REFINE_SUMMARY}} | {{DSL_REFINE_REASON}} |
