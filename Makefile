# trellis — development tasks

.PHONY: check fmt lint test bdd install

# The gate: format, lint, tests. It must be green before a round's pull request is opened.
check: fmt lint test

fmt:
	cargo fmt --check

lint:
	cargo clippy --all-targets --locked -- -D warnings

test:
	cargo test --locked

# Focused runs:  make bdd ARGS="--input 'specs/truth/features/cli/queue/*.feature'"   or   ARGS="--name 'two prompts'"
bdd:
	cargo test --locked --test bdd -- $(ARGS)

install:
	cargo install --locked --path .
