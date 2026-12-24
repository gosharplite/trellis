# Tech Stack Summary

## Tech Stack Overview

### Terminal program (`cli`)

| Category | Adopted Technology | Purpose |
| --- | --- | --- |
| Language | Rust (stable, edition 2024) | The product and its tests |
| Terminal | `crossterm` | Raw mode, keys, paste, cursor movement, clearing lines |
| Writing to the terminal | A thread of its own (standard library), fed in order by the loop | The loop never waits for a terminal that does not read; a line of a turn counts as shown when the terminal has taken it |
| Character width | `unicode-width` | Placing the cursor and cutting lines with wide characters |
| Processes and signals | `rustix`, `signal-hook` | Sessions of their own for turns and jobs; ending them; noticing that the terminal closes |
| Local connection | Unix domain socket (standard library) | `trellis bg` reaches the trellis that serves the turn |
| Output of a job | A pipe; the running program started once more per job, as `trellis copy-output <log>`, in a session of its own, copies it into the log; why something could not be written goes to trellis on that process's standard error, and into `<log>.incomplete` for a later trellis | A job cannot empty or cut its log; the copying outlives a trellis that is killed; a report says when the log is not whole |
| Agent program | `tellme`, found on `PATH`, unchanged; started as `tellme -r` with the prompt on its standard input, at most 1,048,576 bytes | Runs one turn |

### Data

| Category | Adopted Technology | Purpose |
| --- | --- | --- |
| Kept state | JSON file, `serde` and `serde_json` | Jobs and waiting prompts in the StateFolder |
| Exclusive use | File lock (standard library) | Marks a workspace as served |
| Temporary folder | `tempfile` | Home of the socket; fresh workspaces in tests |

### Testing & Verification

| Category | Adopted Technology | Purpose |
| --- | --- | --- |
| `cli` BDD techstack | `cucumber` (Rust), test target `bdd`, on `tokio` | End to end: runs the `cli` Gherkin against the built program |
| Terminal in tests | `portable-pty`, `vt100` | Types into the program and reads what a terminal shows |
| Agent program in tests | A stand-in `tellme` script that takes exactly `tellme -r` and the prompt on standard input | Records each run and answers as the scenario says; any other call is recorded as refused |
| Jobs in tests | A stand-in job script | A job the scenario controls |
| Shell of the stand-ins | `bash`, the one the system brings: 3.2 on macOS, 5 on Linux | The stand-ins run on both without another tool |
| Helper of the stand-ins | The test program `bdd` itself, called as `$STANDIN_HELPER standin …` | A process in a session of its own; the time in microseconds where the shell has none; cutting its standard output to nothing; starting a program under a limit on the size of files |
| Unit tests | `cargo test` | Claims that cannot be observed from outside |
| Patience of a check | Seconds for what a process has to begin or to write down (10 s); a fraction of a second only for a silence that is itself the sign | A check is not red because a machine was busy |
| Gate | `make check`: `rustfmt`, `clippy`, `cargo test` | Format, lint and tests in one command |
| Systems of the gate | macOS and Linux | The gate passes on both for the same commit |

## Excluded Technologies

- A full-screen interface framework (`ratatui`)
- An async runtime in the product
- A database
- Network connections of trellis's own
