.PHONY: check generate rust

check:
	buf format --diff --exit-code
	buf build
	buf lint

generate:
	buf generate

rust: check
	mkdir -p dist
	buf build --as-file-descriptor-set -o dist/lmspec.binpb
	cargo build
