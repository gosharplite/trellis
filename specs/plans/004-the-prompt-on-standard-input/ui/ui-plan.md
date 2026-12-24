# UI Plan: The prompt on standard input

Terminal mode. The conversation screen of round 001 stays as it is; this round adds one notice.

## Screens & Flows

| Screen | When | What is new |
| --- | --- | --- |
| [`screens/10-prompt-too-long.txt`](screens/10-prompt-too-long.txt) | The operator presses Enter on a prompt of more than 1,048,576 bytes | A notice in the conversation; the text stays on the input line |

## The notice

```text
◆ the prompt is too long: 1,048,577 bytes, at most 1,048,576. It was not sent and is still on the input line.
```

- It is a notice like the others of trellis (the same mark and colour as `job 1 started`).
- Both numbers are bytes, with thousands separated by commas.
- It appears once for each Enter on a prompt that is too long.

## What does not change

- Keys: Enter sends, as before. No key is added.
- The status line: no Turn starts and nothing waits, so it stays as it was.
- The input line shows the end of the text around the cursor, as it does for any text longer than the line.
