# Queue DSL

The order of the turns. Shared rows: [`../dsl.md`](../dsl.md).

## Given

| DSL Sentence | Gherkin Params | Data Table Params | Default Params | cucumber Implementation Semantics |
| --- | --- | --- | --- | --- |
| `these are waiting, in the order they came:` | none | Supported: `waiting` (required, string): the text of an operator prompt, or `report of job N`. | none | `Invocation`: for a prompt: its text and Enter. For a report: `trellis bg` with a command that ends at once, by the held stand-in. `Working state`: a turn is held open. `Landing`: after each row the status line counts one more. `Captured outputs`: what the terminal shows from then on. `No-check`: the order in which they will run. |
