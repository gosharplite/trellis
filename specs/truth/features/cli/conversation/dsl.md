# Conversation DSL

The screen as the place of the conversation. Shared rows: [`../dsl.md`](../dsl.md).

## Given

| DSL Sentence | Gherkin Params | Data Table Params | Default Params | cucumber Implementation Semantics |
| --- | --- | --- | --- | --- |
| `the operator has chosen the workspace "{workspace}"` | `workspace`: string; the name of the workspace folder. | Not supported | `workspace folder`: a fresh temporary folder with that name. | `Invocation`: none. `Working state`: no workspace yet. `Landing`: a fresh folder; `TELL_ME_HOME` names it. `Captured outputs`: none. `No-check`: trellis has not been started. |
| `no workspace is chosen` | none | Not supported | none | `Invocation`: none. `Working state`: no workspace. `Landing`: `TELL_ME_HOME` is not set. `Captured outputs`: none. `No-check`: trellis has not been started. |
| `the chosen workspace is not a folder` | none | Not supported | `path`: a name in a temporary folder that does not exist. | `Invocation`: none. `Working state`: no such folder. `Landing`: `TELL_ME_HOME` names the missing path. `Captured outputs`: none. `No-check`: trellis has not been started. |
| `the operator has typed "{text}" without sending it` | `text`: string; left on the input line. | Not supported | none | `Invocation`: `{text}`, typed without Enter. `Working state`: an open conversation. `Landing`: the input line holds `{text}`. `Captured outputs`: what the terminal shows from then on. `No-check`: that it stays, which the Then step verifies. |
| `a reply has appeared after the operator typed "{text}"` | `text`: string; left on the input line. | Not supported | `workspace`: a fresh `garden`. | `Invocation`: a prompt with Enter, then `{text}` without Enter; the held turn is then released. `Working state`: an open conversation. `Landing`: the reply is on the screen; no turn is running. `Captured outputs`: what the terminal shows from then on. `No-check`: the input line. |
| `the turn for "{prompt}" will fail with exit code {code}, saying "{reason}"` | `prompt`: string; the prompt it applies to. `code`: integer; the exit code of `tellme`. `reason`: string; what `tellme` says. | Not supported | `workspace`: a fresh `garden` with an open conversation. | `Invocation`: none. `Working state`: an open conversation. `Landing`: the stand-in will print `{reason}` on standard error and exit with `{code}`. `Captured outputs`: none. `No-check`: the prompt has not been sent. |
| `a turn has failed in the open conversation` | none | Not supported | `exit code`: 3. | `Invocation`: a prompt whose run the stand-in ends with exit code 3. `Working state`: an open conversation. `Landing`: the stand-in has recorded the end of the run. `Captured outputs`: what the terminal shows from then on. `No-check`: how the failure is shown. |
| `the reply to "{prompt}" will hold sequences that clear the screen and rename the window` | `prompt`: string; the prompt it applies to. | Not supported | `reply`: the text "before the sequence", then the sequences, then "after the sequence". | `Invocation`: none. `Working state`: an open conversation. `Landing`: the stand-in will print that reply. `Captured outputs`: none. `No-check`: the prompt has not been sent. |
| `the turn for "{prompt}" will leave a process behind that keeps its output open` | `prompt`: string; the prompt it applies to. | Not supported | `process`: sleeps for 60 seconds in a session of its own, with the streams of the run. | `Invocation`: none. `Working state`: an open conversation. `Landing`: the stand-in will start the process and exit 0. `Captured outputs`: none. `No-check`: the prompt has not been sent. |

## When

| DSL Sentence | Gherkin Params | Data Table Params | Default Params | cucumber Implementation Semantics |
| --- | --- | --- | --- | --- |
| `trellis is started without a terminal` | none | Not supported | none | `Invocation`: `trellis` with no arguments, its standard streams not a terminal. `Working state`: a chosen workspace. `Landing`: the end of the program. `Captured outputs`: `stdout`, `stderr` and the exit status. `No-check`: the refusal. |
| `the operator sends an empty line` | none | Not supported | none | `Invocation`: Enter alone. `Working state`: an open conversation with an empty input line. `Landing`: none. `Captured outputs`: what the terminal shows from then on. `No-check`: that nothing runs. |
| `the operator pastes these lines and sends them:` | none | Supported: `line` (required, string): one line of the pasted text. | none | `Invocation`: the lines, joined by line breaks, as one paste of the terminal, then Enter. `Working state`: an open conversation. `Landing`: trellis has taken the text. `Captured outputs`: what the terminal shows from then on. `No-check`: the turn. |
| `the operator adds "{text}" and sends the line` | `text`: string; typed after what is on the line. | Not supported | none | `Invocation`: `{text}` and Enter. `Working state`: an input line that holds text. `Landing`: trellis has taken the line. `Captured outputs`: what the terminal shows from then on. `No-check`: the turn. |
| `the agent reports the progress "{text}"` | `text`: string; one line. | Not supported | none | `Invocation`: none; the held stand-in prints `{text}` on its standard error. `Working state`: a turn is held open. `Landing`: the line is written. `Captured outputs`: what the terminal shows from then on. `No-check`: that it is shown. |

## Then

| DSL Sentence | Gherkin Params | Data Table Params | Default Params | cucumber Implementation Semantics |
| --- | --- | --- | --- | --- |
| `one turn runs with exactly these lines:` | none | Supported: `line` (required, string): one line of the prompt. | none | `Must-check`: `Filesystem State`: the stand-in records exactly one further run, and its prompt is the lines joined by line breaks. |
| `the input line still holds "{text}"` | `text`: string; the whole typed text. | Not supported | none | `Must-check`: `Stdout`: the last line of the screen is the input mark and `{text}`, with the cursor after it. |
| `the control sequences have had no effect` | none | Not supported | none | `Must-check`: `Stdout`: what was shown before the reply is still on the screen, "after the sequence" is below "before the sequence". `Should Not Happen`: the window title has not been set by the reply. |
| `the turn ends although the process is still there` | none | Not supported | `wait`: up to 5 seconds. | `Must-check`: `Stdout`: the status line says `ready`. `Filesystem State`: the process left behind is alive and leads a session of its own. |
