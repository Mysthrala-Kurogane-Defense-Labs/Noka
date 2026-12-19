IMPL ?= rust
ifeq ($(origin OS),environment)
OS := host
endif
OS ?= host
ARCH ?= host
PROFILE ?= dev
FLAVOR ?= minimal
tasks := build dev fmt lint test conformance bench audit sbom ci
.PHONY: help rust elixir check-mirror $(tasks)
help:
	@echo "make $(tasks) IMPL=rust|elixir|all OS=host|linux|macos|windows ARCH=host|x86_64|aarch64|wasm32 PROFILE=dev|release FLAVOR=minimal|web|local|industrial|full"
rust elixir:
	@$(MAKE) build IMPL=$@
check-mirror:
	@sh ops/test.sh
export OS ARCH PROFILE FLAVOR IMPL
ifeq ($(IMPL),all)
stacks := rust elixir
else ifeq ($(IMPL),rust)
stacks := rust
else ifeq ($(IMPL),elixir)
stacks := elixir
else
$(error Invalid IMPL)
endif
$(tasks):
	@$(foreach stack,$(stacks),$(MAKE) -C $(stack) $@ IMPL=$(stack) && ) echo "Completed $@"
