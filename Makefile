.PHONY: check generate rust test

check:
	buf format --diff --exit-code
	buf build
	buf lint

generate:
	buf generate

rust: check
	cargo build --locked

test: check
	cargo test --locked
