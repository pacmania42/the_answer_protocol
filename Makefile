CARGO ?= cargo

.PHONY: build test lint lint-code clean run-server run-client run-gui

build:
	$(CARGO) build --workspace

test:
	$(CARGO) test --workspace

lint: lint-code
	@if [ -x ./tools/gitinette ]; then ./tools/gitinette --repo .; else echo "gitinette: not found, skipped"; fi

lint-code:
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy --workspace --all-targets -- -D warnings

run-server:
	$(CARGO) run -p tap-server

run-client:
	$(CARGO) run -p tap-cli

run-gui:
	$(CARGO) run -p tap-gui

clean:
	$(CARGO) clean
