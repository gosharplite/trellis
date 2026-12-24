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

## Moved in S15 · 2026-12-24

| Task | What | Status |
|:---|:---|:---|
| T3 | Later rounds — the two weaknesses of trellis that are left of the three in [issue #9](https://github.com/gosharplite/trellis/issues/9), which lose data in ordinary use; both are from the [first review](https://github.com/gosharplite/trellis/pull/2#pullrequestreview-6491594608) of round 001. In the order proposed, one round each: a terminal that stops reading loses the end of a reply and blocks trellis · a job can wipe its own log. The first of the three, the prompt to `tellme` on standard input, was task T6, round 004, closed in S14. The other eight items the reviews left (what a killed trellis left running, its socket folder, a report that keeps failing, a prompt that looks cut off, the test for saving before showing, `ESC b` and `ESC f`, an unreadable log, an ignored `SIGHUP`) were set aside by the operator on 2026-12-24 and stay described in [issue #8](https://github.com/gosharplite/trellis/issues/8), closed. The four scenarios that failed on macOS were task T4, round 002, closed in S10. Findings F2 and F3 were task T5, round 003, closed in S12 | DONE |
| T7 | Round 005 — a terminal that stops reading: no line of a reply is lost, and trellis goes on reacting. The second item of [issue #9](https://github.com/gosharplite/trellis/issues/9), taken out of T3. Done when its pull request to `main` is open with `make check` green on the Mac; before the merge the gate and the private-names scan are run on the Linux workstation, over the round's branch | DONE |
| T8 | Round 006 — a job cannot wipe its own log: all of its output is kept, whatever it does with its standard output and standard error. The third and last item of [issue #9](https://github.com/gosharplite/trellis/issues/9), taken out of T3. Done when its pull request to `main` is open with `make check` green on the Mac; before the merge the gate and the private-names scan are run on the Linux workstation, over the round's branch | DONE |

## Moved in S16 · 2026-12-25

| Task | What | Status |
|:---|:---|:---|
| T10 | Round 007 — a job's log that cannot be written: no report says that output is missing when none is (F6), none is held back (F7), and none keeps quiet about output that is missing (F8). [Issue #13](https://github.com/gosharplite/trellis/issues/13), taken out of T9. Done when its pull request to `main` is open with `make check` green on the Linux workstation and on the Mac, and the private-names scan has been run over the round's branch | DONE |
