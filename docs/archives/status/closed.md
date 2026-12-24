# Closed queue rows

Rows moved verbatim from the queue of [STATUS.md](../../../STATUS.md) at a closeout, under the session that moved them.

## Moved in S3 · 2026-12-24

| Task | What | Status |
|:---|:---|:---|
| T1 | Write the constitution with `/axb-constitution`: `.agents/constitution/` with the decision surface `docs/decisions/`, English as project language, and the rules this repository already has. Done when the files the later skills read by name exist and the operator has accepted them. Accepted 2026-12-24, without `skills/axb-api-plan/openapi.md` (D18) | DONE |

## Moved in S5 · 2026-12-24

| Task | What | Status |
|:---|:---|:---|
| T2 | Round 001 — the conversation screen plus one background job that reports (the first slice of `gosharplite/tellme` issue #216); scope, acceptance criteria and open questions in [issue #1](https://github.com/gosharplite/trellis/issues/1). Done when its pull request to `main` is open with `make check` green: [pull request #2](https://github.com/gosharplite/trellis/pull/2) | DONE |

## Moved in S10 · 2026-12-24

| Task | What | Status |
|:---|:---|:---|
| T4 | Round 002 — `make check` passes on macOS: the four scenarios that fail there, taken out of T3; scope and findings in [issue #4](https://github.com/gosharplite/trellis/issues/4). Done when its pull request to `main` is open with `make check` green on the Mac; before the merge the gate and the private-names scan are run on the Linux workstation, over the round's branch | DONE |

## Moved in S12 · 2026-12-24

| Task | What | Status |
|:---|:---|:---|
| T5 | Round 003 — the gate on the Mac can be believed: the unit test that fails in bursts ([issue #6](https://github.com/gosharplite/trellis/issues/6), finding F2) and the scenario that failed once (finding F3), taken out of T3. Done when its pull request to `main` is open with `make check` green on the Mac 20 times in a row; before the merge the gate and the private-names scan are run on the Linux workstation, over the round's branch | DONE |

## Moved in S14 · 2026-12-24

| Task | What | Status |
|:---|:---|:---|
| T6 | Round 004 — the prompt reaches `tellme` on standard input: the first item of [issue #9](https://github.com/gosharplite/trellis/issues/9), taken out of T3. Done when its pull request to `main` is open with `make check` green on the Mac; before the merge the gate and the private-names scan are run on the Linux workstation, over the round's branch | DONE |
