# Lifecycle DSL

The end of trellis and the next start. Shared rows: [`../dsl.md`](../dsl.md).

## Given

| DSL Sentence | Gherkin Params | Data Table Params | Default Params | cucumber Implementation Semantics |
| --- | --- | --- | --- | --- |
| `the operator has asked to leave once` | none | Not supported | none | `Invocation`: Ctrl+D on an empty input line. `Working state`: a job is running. `Landing`: trellis is waiting for a second Ctrl+D. `Captured outputs`: what the terminal shows from then on. `No-check`: the question. |
| `job {number} has ended and left a process behind` | `number`: integer; the job. | Not supported | `workspace`: a fresh `garden`. `process`: sleeps for 60 seconds in the job's process group. | `Invocation`: `trellis bg` with a shell line that starts the process and ends, by the held stand-in. `Working state`: an open conversation. `Landing`: the job has ended, its report has been handled, and the process is alive. `Captured outputs`: what the terminal shows from then on. `No-check`: the report. |
| `a turn is running that prints without end` | none | Not supported | `workspace`: a fresh `garden`. `output`: lines on standard error, as fast as they can be written. | `Invocation`: a prompt whose run prints until it is ended. `Working state`: an open conversation. `Landing`: the screen shows the output. `Captured outputs`: what the terminal shows from then on. `No-check`: how much is shown. |
| `the terminal closed while job {number} was running` | `number`: integer; the job. | Not supported | `workspace`: a fresh `garden`. | `Invocation`: as in `job {number} is running`; then the terminal is closed. `Working state`: an open conversation. `Landing`: trellis has ended; the workspace keeps its state. `Captured outputs`: none. `No-check`: the kept state. |
| `trellis was killed while job {number} was running` | `number`: integer; the job. | Not supported | `signal`: 9, to trellis alone; the job is ended by the scenario afterwards. | `Invocation`: as in `job {number} is running`; then trellis is killed. `Working state`: an open conversation. `Landing`: trellis is gone and could write nothing. `Captured outputs`: none. `No-check`: the kept state. |
| `trellis is open again after job {number} was cut off` | `number`: integer; the job. | Not supported | none | `Invocation`: as in `the terminal closed while job {number} was running`; then `trellis` in a new terminal. `Working state`: the kept state of the first trellis. `Landing`: a second trellis serves the workspace. `Captured outputs`: what the terminal shows from then on. `No-check`: what it shows. |
| `trellis is open again after the terminal closed on the waiting report of job {number}` | `number`: integer; the job. | Not supported | none | `Invocation`: the job ends while a turn is held open; the terminal is closed; then `trellis` in a new terminal. `Working state`: the kept state of the first trellis. `Landing`: a second trellis serves the workspace. `Captured outputs`: what the terminal shows from then on. `No-check`: what it shows. |
| `the terminal closed while the prompt "{prompt}" was waiting` | `prompt`: string; sent while a turn was running. | Not supported | `workspace`: a fresh `garden`. | `Invocation`: `{prompt}` and Enter while a turn is held open; then the terminal is closed. `Working state`: an open conversation. `Landing`: trellis has ended. `Captured outputs`: none. `No-check`: the kept state. |
| `the terminal closed while the prompt "{prompt}" was running` | `prompt`: string; its turn is held open. | Not supported | `workspace`: a fresh `garden`. | `Invocation`: as in `a turn is running for the prompt "{prompt}"`; then the terminal is closed. `Working state`: an open conversation. `Landing`: trellis has ended. `Captured outputs`: none. `No-check`: the kept state. |
| `the kept state of the chosen workspace is damaged` | none | Not supported | `content`: half a JSON object. | `Invocation`: none. `Working state`: a fresh workspace. `Landing`: `state.json` holds the damaged content. `Captured outputs`: none. `No-check`: trellis has not been started. |
| `a second trellis has been refused on the workspace of the open conversation` | none | Not supported | `workspace`: a fresh `garden`. | `Invocation`: `trellis` in a second terminal while the first is open. `Working state`: an open conversation. `Landing`: the second trellis has ended. `Captured outputs`: its exit status. `No-check`: the message. |

## When

| DSL Sentence | Gherkin Params | Data Table Params | Default Params | cucumber Implementation Semantics |
| --- | --- | --- | --- | --- |
| `the terminal closes` | none | Not supported | none | `Invocation`: none; the terminal of trellis is closed. `Working state`: trellis is open. `Landing`: trellis is told by the system that its terminal is gone. `Captured outputs`: none. `No-check`: what ends. |
| `the operator asks to leave` | none | Not supported | none | `Invocation`: Ctrl+D on an empty input line. `Working state`: trellis is open. `Landing`: none. `Captured outputs`: the screen, and the exit status when it has ended. `No-check`: whether it leaves. |
| `the operator starts a second trellis on the same workspace` | none | Not supported | none | `Invocation`: `trellis` with no arguments, in a second terminal, with the same `TELL_ME_HOME`. `Working state`: the workspace is served. `Landing`: none. `Captured outputs`: the second screen and the exit status. `No-check`: the refusal. |

## Then

| DSL Sentence | Gherkin Params | Data Table Params | Default Params | cucumber Implementation Semantics |
| --- | --- | --- | --- | --- |
| `within {seconds} seconds nothing that trellis started is still running` | `seconds`: integer; the limit. | Not supported | none | `Must-check`: `Filesystem State`: the recorded processes of trellis, of the turn and of the job are gone. |
| `the kept state lists job {number} as "{state}"` | `number`: integer; the job. `state`: string; a value of `job_state`. | Not supported | none | `Must-check`: `Filesystem State`: `state.json` lists the job with that state. |
| `trellis has ended with exit code {code}` | `code`: integer; the exit status. | Not supported | none | `Must-check`: `Exit Code`: `{code}`. `Stdout`: the terminal is back in its ordinary mode, with the cursor on a line of its own. |
| `trellis is still open` | none | Not supported | none | `Must-check`: `Stdout`: the status line is shown. `Should Not Happen`: the process has ended. |
| `job {number} has not been started again` | `number`: integer; the job. | Not supported | none | `Must-check`: `Filesystem State`: the job's command has recorded one start only. `Should Not Happen`: the kept state lists a job as running. |
| `the kept state is unchanged` | none | Not supported | none | `Must-check`: `Filesystem State`: `state.json` holds the same bytes as before the start. |
