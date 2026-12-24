Date: 2026-12-24 18:09:41 CST

# `uv` on the Mac

> **Status**: ✅ COMPLETED 2026-12-24 (approved by the operator: "Yes, install it with Homebrew"; execution record in
> §5) · **Scope**: the Mac (outside this repository), and `STATUS.md`. No product code, no `specs/`.

## 1. Context

A round's steps run the DSL audit script of `aixbdd-en` with `uv run`. The Mac had no `uv`, so a round could not be
done there. The operator asked for it, after the Rust toolchain
([2026-12-24-rust-toolchain-on-the-mac.md](2026-12-24-rust-toolchain-on-the-mac.md)).

Readings on the Mac before the change, 2026-12-24:

| Fact | Reading | How measured |
|:---|:---|:---|
| `uv` | absent: not on the path, not in the home folder's two usual places | `command -v uv`, `ls` |
| Homebrew | offers `uv` 0.14.0, not installed | `brew info --json=v2 uv` |
| The Linux workstation | `uv` 0.12.5 | the tooling table of `STATUS.md` |

## 2. What changes

1. **Outside the repository**: `brew install uv`. The program is put where Homebrew's programs already are, which is on
   the path; no shell profile is edited. uv's own installer was not used, because it installs into the home folder and
   edits a profile.
2. **`STATUS.md`**: a row *`uv` on the Mac* in the tooling table; the handoff no longer says that `uv` is missing there.

## 3. Verification

```bash
uv --version                                                                   # expect: one version line
uv run <aixbdd-en>/skills/axb-gherkin-and-dsl/scripts/audit_feature_dsl_topology.py --help; echo "exit: $?"   # expect: the usage text, exit: 0
```

## 4. Rollback

`brew uninstall uv`. In `STATUS.md`, `git revert` of this plan's commit.

## 5. Execution record [COMPLETED] — 2026-12-24

- Installed: `uv` 0.14.0 from Homebrew, 35 MB. No shell profile was edited. The Mac is two minor versions ahead of the
  Linux workstation (0.12.5).
- The DSL audit script started under `uv run` and printed its usage text, exit 0. It was not run over the features.
- The working tree was clean afterwards.
