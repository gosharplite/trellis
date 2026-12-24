# CLI shared DSL (interface root)

Interface: `cli`. Rows used by two or more modules; the rows of one module are in `{module}/dsl.md`.

Words of the semantics column: **the stand-in** is the script that plays `tellme`; it records the prompt, the start and the
end of every run, and a scenario can hold a run open. **The screen** is what a terminal shows of trellis's `Stdout`, lines that
have scrolled away included. **Further turns** are the runs the stand-in records after the last Given step.

## Given

| DSL Sentence | Gherkin Params | Data Table Params | Default Params | cucumber Implementation Semantics |
| --- | --- | --- | --- | --- |
| `a conversation is open on the workspace "{workspace}"` | `workspace`: string; the name of the workspace folder. | Not supported | `workspace folder`: a fresh temporary folder with that name. | `Invocation`: `trellis` with no arguments, in a new terminal of 100 columns and 30 rows, `TELL_ME_HOME` naming the workspace and the stand-in `tellme` first on `PATH`. `Working state`: a fresh workspace. `Landing`: trellis serves the workspace. `Captured outputs`: what the terminal shows from then on. `No-check`: the opening itself, which `opening-the-conversation` verifies. |
| `a turn is running for the prompt "{prompt}"` | `prompt`: string; the text the operator sent. | Not supported | `workspace`: the one of the scenario, or a fresh `garden` when none is open yet. | `Invocation`: `{prompt}` and Enter, typed into the open conversation. `Working state`: an open conversation; the stand-in holds this run open. `Landing`: the stand-in has recorded the start of the run and not its end. `Captured outputs`: what the terminal shows from then on. `No-check`: the reply, which has not been given yet. |
| `job {number} is running` | `number`: integer; the number trellis gave the job. | Not supported | `workspace`: a fresh `garden` when no conversation is open yet. | `Invocation`: `trellis bg` with a command that waits for the scenario, run by the stand-in inside a turn, which then ends. `Working state`: an open conversation. `Landing`: the job's process is alive and no turn is running. `Captured outputs`: the number printed by `trellis bg`. `No-check`: the start of a job, which `starting-a-job` verifies. |
| `a turn is running while job {number} is running` | `number`: integer; the number of the job. | Not supported | `prompt`: "look after the garden". | `Invocation`: as in `job {number} is running`, then as in `a turn is running for the prompt "{prompt}"`. `Working state`: an open conversation. `Landing`: the job's process is alive and the stand-in holds the run open. `Captured outputs`: what the terminal shows from then on. `No-check`: the order in which the two were started. |
| `a turn is running for the report of job {number}` | `number`: integer; the job. | Not supported | `workspace`: a fresh `garden`. | `Invocation`: as in `job {number} is running`; the job then ends, and the stand-in holds the run for its report open. `Working state`: an open conversation. `Landing`: the stand-in has recorded the start of the run and not its end. `Captured outputs`: what the terminal shows from then on. `No-check`: the content of the report. |

## When

| DSL Sentence | Gherkin Params | Data Table Params | Default Params | cucumber Implementation Semantics |
| --- | --- | --- | --- | --- |
| `the operator starts trellis` | none | Not supported | `environment`: the one arranged by the Given steps. | `Invocation`: `trellis` with no arguments, in a new terminal of 100 columns and 30 rows. `Working state`: the workspace, or its absence, as arranged. `Landing`: a running trellis, or its end. `Captured outputs`: the screen, and the exit status when it has ended. `No-check`: whether the start was accepted. |
| `the operator sends the prompt "{prompt}"` | `prompt`: string; typed as it is. | Not supported | none | `Invocation`: `{prompt}` and Enter, typed into the open conversation. `Working state`: an open conversation, with or without a running turn. `Landing`: trellis has taken the line: the input line is empty. `Captured outputs`: what the terminal shows from then on. `No-check`: whether and when a turn runs for it. |
| `the running turn ends` | none | Not supported | `turn`: the one held open by the Given steps. `reply`: "reply to: " and the prompt. | `Invocation`: none; the stand-in is released. `Working state`: a turn is held open. `Landing`: the stand-in prints its reply and exits 0. `Captured outputs`: what the terminal shows from then on. `No-check`: what runs next. |
| `job {number} ends with exit code {code}` | `number`: integer; the job. `code`: integer; its exit code. | Not supported | `output`: nothing is printed. | `Invocation`: none; the job's command is told to exit with `{code}`. `Working state`: the job is running. `Landing`: the job's process has ended. `Captured outputs`: what the terminal shows from then on. `No-check`: the report. |

## Then

| DSL Sentence | Gherkin Params | Data Table Params | Default Params | cucumber Implementation Semantics |
| --- | --- | --- | --- | --- |
| `the screen shows "{text}"` | `text`: string; part of a line. | Not supported | `wait`: up to 10 seconds. | `Must-check`: `Stdout`: the screen holds `{text}`. |
| `turns run for these prompts, in this order:` | none | Supported: `prompt` (required, string): the text of an operator prompt, or `report of job N` for the wake prompt of job N. | `count`: the further turns are exactly the rows. | `Must-check`: `Filesystem State`: the stand-in's record holds one further run per row, in this order, each with exactly that prompt, each started after the one before had ended. `Should Not Happen`: no other further run is recorded. |
| `no further turn runs` | none | Not supported | `wait`: half a second of quiet. | `Must-check`: `Should Not Happen`: the stand-in records no further run. `Stdout`: trellis still shows its status line. |
| `the turn is still running` | none | Not supported | `turn`: the one held open by the Given steps. | `Must-check`: `Filesystem State`: the stand-in has recorded no end of the run, and its process is alive. |
| `the reply to "{prompt}" appears after the prompt` | `prompt`: string; the prompt sent before. | Not supported | `reply`: the stand-in's "reply to: " and the prompt. | `Must-check`: `Stdout`: the screen holds the prompt with its mark and, below it, the reply. |
| `the command is refused with a line that names "{text}"` | `text`: string; what the message must mention. | Not supported | `command`: the last one that was run. | `Must-check`: `Exit Code`: not 0. `Stderr`: exactly one line, starting with `trellis: ` and holding `{text}` (in a terminal, where both streams meet, the line is read from the screen). `Should Not Happen`: no turn runs. |
| `the report gives the command of job {number}, the result "{result}" and the file with its output` | `number`: integer; the job. `result`: string; how it ended. | Not supported | none | `Must-check`: `Filesystem State`: the wake prompt of job `{number}`, as recorded by the stand-in, holds the lines `job`, `command`, `result` and `output file`; the command is the one that was started, the result begins with `{result}`, and the file exists. |
| `the command line of the running turn does not hold "{text}"` | `text`: string; a part of the turn's prompt. | Not supported | `turn`: the one held open by the Given steps. | `Must-check`: `Filesystem State`: the prompt the stand-in recorded for the turn holds `{text}`. `Stdout`: the command line of the turn's process, as `ps` shows it to every user, names `tellme`. `Should Not Happen`: that command line holds `{text}`. |
