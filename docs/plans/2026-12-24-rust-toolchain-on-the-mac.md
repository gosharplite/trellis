Date: 2026-12-24 17:56:07 CST

# The Rust toolchain on the Mac

> **Status**: ✅ COMPLETED 2026-12-24 (approved by the operator: "Yes, install it and run make check"; execution record
> in §5) · **Scope**: the Mac's home folder (outside this repository), and `STATUS.md`. No product code, no `specs/`.

## 1. Context

Decision D6 (S1) kept the Rust toolchain on the Linux workstation only, "for now". A session on the Mac could
therefore not build, lint or test. The operator asked for the toolchain on the Mac.

Readings on the Mac before the change, 2026-12-24:

| Fact | Reading | How measured |
|:---|:---|:---|
| Host | macOS 27.2.1, arm64 | `sw_vers`, `uname -m` |
| Rust | no `rustup`, `rustc` or `cargo`; no `~/.cargo`, no `~/.rustup`; 0 Rust formulae in Homebrew | `command -v`, `ls -d`, `brew list --formula` |
| C compiler and linker | present, from the Command Line Tools | `command -v cc`, `xcode-select -p` |
| Shell profiles | 0 of them name cargo | `grep -l cargo` over the profiles, counted |
| The crate | edition 2024, no pinned toolchain file | `Cargo.toml`, `ls rust-toolchain*` |

## 2. What changes

1. **Outside the repository**: Rust stable is installed with `rustup`, default profile (it holds `clippy` and
   `rustfmt`), into `~/.rustup` and `~/.cargo`. The installer runs with `--no-modify-path`: no shell profile is edited.
   The bootstrap's Read 3 already sources `~/.cargo/env`, so a session finds cargo.
2. **`STATUS.md`**: D6 says the toolchain is on both machines; the row *Toolchain on the Mac* holds the measured
   versions and the first reading of `make check` on macOS.
3. Nothing else. `uv` stays absent on the Mac. A failure of `make check` on macOS is reported and recorded, not
   repaired: a repair is product behaviour and needs a round.

## 3. Verification

```bash
. "$HOME/.cargo/env"; rustc --version; cargo --version; cargo clippy --version; rustfmt --version   # expect: four version lines
make check; echo "make check exit: $?"                                                               # the reading is recorded, whatever it is
```

## 4. Rollback

`rustup self uninstall` removes `~/.rustup` and `~/.cargo`; no shell profile was touched. In `STATUS.md`, D6 and the
tooling row go back to their S6 wording with `git revert` of this plan's commit.

## 5. Execution record [COMPLETED] — 2026-12-24

- Installed: `rustup` 1.29.4; `rustc` 1.100.1, `cargo` 1.100.1, `clippy` 0.1.100, `rustfmt` 1.11.0 — the same compiler
  version as on the Linux workstation. `~/.rustup` 1.4 GB, `~/.cargo` 11 MB. No shell profile was edited.
- `make check` on macOS: **failed** (exit 2). Format and `clippy` passed; 25 unit tests passed; of the features, 68 of
  72 scenarios and 241 of 245 steps passed. A second run of the features alone failed in the same four steps:

  | Feature file, line | Step | What the step said |
  |:---|:---|:---|
  | `cli/conversation/showing-a-turn.feature`:45 | the turn ends although the process is still there | the process left behind is gone |
  | `cli/jobs/reporting-a-job.feature`:59 | the report leaves the output out, and its file holds all 1000 lines | the file holds 1002 lines |
  | `cli/jobs/starting-a-job.feature`:22 | the output of job 1 names the folder "shed" and "rake" | the expected text did not appear in the output file within 10 s |
  | `cli/lifecycle/starting-again.feature`:16 | trellis was killed by the first act of job 1 | a number could not be parsed |

  Whether each is a fault of the program or of the test steps on macOS was not examined.
- The working tree was clean after both runs.
