EDITION := $(shell awk -F'"' '/^edition = / { print $$2; exit }' Cargo.toml)

.PHONY: check fmt fmt-check clippy test deny

check: fmt-check clippy test deny

fmt:
	cargo fmt --all
	rustfmt --edition $(EDITION) lints/*/ui/*.rs

fmt-check:
	cargo fmt --all --check
	rustfmt --edition $(EDITION) --check lints/*/ui/*.rs

clippy:
	cargo clippy --workspace --all-targets --locked -- -D warnings

test:
	cargo test --locked

deny:
	cargo deny check
