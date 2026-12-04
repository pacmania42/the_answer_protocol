CARGO ?= cargo

.PHONY: build run-server run-client run-gui

build:
	$(CARGO) build --workspace

run-server:
	$(CARGO) run -p tap-server

run-client:
	$(CARGO) run -p tap-cli

run-gui:
	$(CARGO) run -p tap-gui
