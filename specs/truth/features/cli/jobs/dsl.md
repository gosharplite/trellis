# Jobs DSL

`trellis bg` and the reports. Shared rows: [`../dsl.md`](../dsl.md).

## Given

| DSL Sentence | Gherkin Params | Data Table Params | Default Params | cucumber Implementation Semantics |
| --- | --- | --- | --- | --- |
| `no trellis can be reached` | none | Not supported | none | `Invocation`: none. `Working state`: `TRELLIS_SOCKET` is not set. `Landing`: an ordinary environment. `Captured outputs`: none. `No-check`: nothing has been run. |
| `the turn for the report of job {number} has failed` | `number`: integer; the job. | Not supported | `workspace`: a fresh `garden`. `exit code`: 3. | `Invocation`: as in `job {number} is running`; the job then ends, and the stand-in ends the run for its report with exit code 3. `Working state`: an open conversation. `Landing`: the stand-in has recorded the end of the run; no turn is running. `Captured outputs`: what the terminal shows from then on. `No-check`: how the failure is shown. |

## When

| DSL Sentence | Gherkin Params | Data Table Params | Default Params | cucumber Implementation Semantics |
| --- | --- | --- | --- | --- |
| `the agent puts a long command in the background` | none | Not supported | `command`: waits until the scenario ends it. | `Invocation`: `trellis bg` with the command as separate arguments, by the held stand-in. `Working state`: a turn is held open. `Landing`: a job. `Captured outputs`: `stdout`, `stderr`, the exit status and the time it took. `No-check`: the job's end. |
| `the agent, in the folder "{folder}" with "{name}" set to "{value}", puts a command in the background that prints both` | `folder`: string; a folder in the workspace. `name`, `value`: string; an environment variable. | Not supported | `command`: one argument, a shell line. | `Invocation`: `trellis bg` with a shell line that prints the resolved path of the working folder and the variable, by the held stand-in in that folder. `Working state`: a turn is held open. `Landing`: a job that ends by itself. `Captured outputs`: `stdout`, `stderr` and the exit status. `No-check`: the report. |
| `the agent puts a program that does not exist in the background` | none | Not supported | `program`: `no-such-program` with one argument. | `Invocation`: `trellis bg no-such-program now`, by the held stand-in. `Working state`: a turn is held open. `Landing`: none: nothing may be started. `Captured outputs`: `stdout`, `stderr` and the exit status. `No-check`: the refusal. |
| `the agent puts a program that does not exist in the background, without arguments` | none | Not supported | `program`: `no-such-program`. | `Invocation`: `trellis bg no-such-program`, by the held stand-in. `Working state`: a turn is held open. `Landing`: none: nothing may be started. `Captured outputs`: `stdout`, `stderr` and the exit status. `No-check`: the refusal. |
| `somebody puts a command in the background with trellis` | none | Not supported | `command`: would create a file named `ran`. | `Invocation`: `trellis bg` with that command, outside any turn. `Working state`: no trellis can be reached. `Landing`: none: nothing may be started. `Captured outputs`: `stdout`, `stderr` and the exit status. `No-check`: the refusal. |
| `job {number} is ended by signal {signal}` | `number`: integer; the job. `signal`: integer; the signal. | Not supported | none | `Invocation`: none; the signal is sent to the job's process. `Working state`: the job is running. `Landing`: the job's process is gone. `Captured outputs`: what the terminal shows from then on. `No-check`: the report. |
| `job {number} prints "{text}" and ends` | `number`: integer; the job. `text`: string; one line. | Not supported | `exit code`: 0. | `Invocation`: none; the job's command is told to print and exit. `Working state`: the job is running. `Landing`: the job's process has ended. `Captured outputs`: what the terminal shows from then on. `No-check`: the report. |
| `job {number} prints {count} lines and ends` | `number`: integer; the job. `count`: integer; lines of 20 characters. | Not supported | `exit code`: 0. | `Invocation`: none; the job's command is told to print and exit. `Working state`: the job is running. `Landing`: the job's process has ended. `Captured outputs`: what the terminal shows from then on. `No-check`: the report. |
| `job {number} asks for a password on the terminal or gives up with exit code {code}` | `number`: integer; the job. `code`: integer; its exit code when there is no terminal. | Not supported | none | `Invocation`: none; the job's command is told to read a line from `/dev/tty`. `Working state`: the job is running. `Landing`: the job's command has begun to do it. `Captured outputs`: what the terminal shows from then on. `No-check`: that the job ends. |

## Then

| DSL Sentence | Gherkin Params | Data Table Params | Default Params | cucumber Implementation Semantics |
| --- | --- | --- | --- | --- |
| `the agent gets the number {number} within {seconds} second, while the job is still running` | `number`: integer; the job. `seconds`: integer; the limit. | Not supported | none | `Must-check`: `Stdout`: `trellis bg` printed `job {number} started`. `Exit Code`: 0. `Filesystem State`: the job's process is alive; the time `trellis bg` took was measured (it is more than 0) and is less than `{seconds}` s. |
| `the output of job {number} names the folder "{folder}" and "{value}"` | `number`: integer; the job. `folder`, `value`: string; what it must hold. | Not supported | none | `Must-check`: `Filesystem State`: the output file of the job holds the resolved path of `{folder}`, with no symbolic link in it, and `{value}`. |
| `no job has been started` | none | Not supported | none | `Must-check`: `Should Not Happen`: the kept state lists a job, or a job number has been printed. |
| `the command has not run` | none | Not supported | `wait`: half a second. | `Must-check`: `Should Not Happen`: the file `ran` exists. |
| `the first line of the report names job {number} and says that it is not user input` | `number`: integer; the job. | Not supported | none | `Must-check`: `Filesystem State`: the first line of the wake prompt recorded by the stand-in holds `job {number}` and `not user input`. |
| `the report holds the output "{text}"` | `text`: string; one line of output. | Not supported | none | `Must-check`: `Filesystem State`: the recorded wake prompt holds the line `| {text}`. |
| `the report leaves the output out, and its file holds all {count} lines` | `count`: integer; the lines printed. | Not supported | none | `Must-check`: `Filesystem State`: the file named in the recorded wake prompt holds `{count}` lines. `Should Not Happen`: the wake prompt holds a line of the output. |
