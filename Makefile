CARGO ?= cargo

.PHONY: build test lint clean run-server run-client run-gui

build:
	$(CARGO) build --workspace

test:
	$(CARGO) test --workspace

lint:
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy --workspace --all-targets -- -D warnings
	@if [ -x ./tools/gitinette ]; then ./tools/gitinette --repo .; else echo "gitinette: not found, skipped"; fi

run-server:
	$(CARGO) run -p tap-server

run-client:
	$(CARGO) run -p tap-cli

run-gui:
	$(CARGO) run -p tap-gui

clean:
	$(CARGO) clean
