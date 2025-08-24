.PHONY: test test-rs test-ts bench bench-rs bench-ts cli-rs cli-ts

ROOT := $(shell pwd)

# Tests
test: test-rs test-ts

test-rs:
	cd rs && cargo test --workspace

test-ts:
	cd ts && bun test

# Benchmarks
bench: bench-rs bench-ts

bench-rs:
	cd rs && cargo bench -p bench || echo "Install criterion and nightly perf tools if needed"

bench-ts:
	cd ts/packages/bench && bun run bench || echo "Install deps with bun if needed"

# CLI examples
cli-rs:
	cd rs && cargo run -p cli -- --help || true

cli-ts:
	cd ts/packages/cli && bun src/index.ts -- --help || true
