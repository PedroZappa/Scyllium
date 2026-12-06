.PHONY: help check check-neovim fmt fmt-check lint bench bench-pipeline bench-presentation probe-hydra probe-hydra-capture probe-strudel phase0 clean

help:
	@printf 'Targets:\n'
	@printf '  check        Run all workspace unit tests\n'
	@printf '  check-neovim Run headless Neovim client tests\n'
	@printf '  fmt          Format Rust sources\n'
	@printf '  fmt-check    Verify Rust formatting\n'
	@printf '  lint         Run clippy with warnings denied\n'
	@printf '  bench        Write a CPU frame baseline to target/phase0-baseline.json\n'
	@printf '  bench-pipeline  Write a full-pipeline baseline to target/phase0-pipeline-baseline.json\n'
	@printf '  bench-presentation  Benchmark the production renderer/backend\n'
	@printf '  probe-hydra  Report local Hydra execution capabilities (no installs)\n'
	@printf '  probe-hydra-capture  Run the approved Chromium/Hydra capture harness\n'
	@printf '  probe-strudel  Validate initHydra() and H() in headless Chromium\n'
	@printf '  phase0       Run checks, benchmarks, and all local probes\n'
	@printf '  clean        Remove build artifacts\n'

check:
	cargo test --workspace

check-neovim:
	./scripts/test-neovim.sh

fmt:
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

lint:
	cargo clippy --workspace --all-targets -- -D warnings

bench:
	@mkdir -p target
	cargo run --quiet -p frame-raster-probe --bin frame-raster-bench > target/phase0-baseline.json
	@printf 'Baseline: target/phase0-baseline.json\n'

bench-pipeline:
	@mkdir -p target
	cargo run --quiet -p kitty-graphics-probe --bin pipeline-bench > target/phase0-pipeline-baseline.json
	@printf 'Pipeline baseline: target/phase0-pipeline-baseline.json\n'

bench-presentation:
	@mkdir -p target
	cargo run --quiet -p scyllium-presentation --bin presentation-bench > target/phase3-presentation-baseline.json
	@printf 'Presentation baseline: target/phase3-presentation-baseline.json\n'

probe-hydra:
	node prototypes/hydra/probe.mjs

probe-hydra-capture:
	@mkdir -p target
	cd prototypes/hydra-harness && node harness.cjs > ../../target/phase0-hydra-capture.json

probe-strudel:
	@mkdir -p target
	cd prototypes/hydra-harness && node strudel-harness.cjs > ../../target/phase0-strudel-validation.json

phase0:
	./scripts/phase0.sh

clean:
	cargo clean
