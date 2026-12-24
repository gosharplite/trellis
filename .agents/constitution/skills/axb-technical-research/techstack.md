# `techstack.md` rules

Applies To: `specs/truth/techstack.md`, written by `/axb-technical-research`.

## Rule 1 - trellis is written in Rust

- Level: `MUST`
- Product code is Rust, on the stable toolchain. Another language for product code takes a new decision by the
  operator.

### Good Example

```md
Language: Rust (stable).
```

### Bad Example

```md
The screen is a Python program that the Rust process starts.
```

## Rule 2 - No choice requires a change to tellme

- Level: `MUST`
- trellis is built against `tellme`'s command line and history files as they are.

### Good Example

```md
A turn is one run of the `tellme` command line.
```

### Bad Example

```md
A turn needs a new flag that will be added to `tellme`.
```
