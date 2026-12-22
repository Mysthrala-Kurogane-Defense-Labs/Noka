include ../targets.mk
host := $(shell elixir -e "IO.write(:erlang.system_info(:system_architecture))")
system := $(if $(findstring win,$(subst darwin,macos,$(host))),windows,$(if $(findstring darwin,$(host)),macos,linux))
cpu := $(if $(findstring aarch64,$(host)),aarch64,$(if $(or $(findstring x86_64,$(host)),$(findstring win32,$(host))),x86_64,unknown))
ifeq ($(filter $(OS),host $(system)),)
$(error Elixir requires matching native OS)
endif
ifeq ($(filter $(ARCH),host $(cpu)),)
$(error Elixir requires matching native architecture)
endif
ifeq ($(filter linux-x86_64 linux-aarch64 macos-aarch64 windows-x86_64,$(system)-$(cpu)),)
$(error Unsupported native Elixir environment)
endif
export NOKA_WEB := $(web)
export NOKA_INDUSTRIAL := $(industrial)
export NOKA_STUDIO := $(studio)
export MIX_BUILD_ROOT := _build/$(system)-$(cpu)-$(FLAVOR)
build:
	mix deps.get --check-locked
ifeq ($(PROFILE),release)
	$(MAKE) release MIX_ENV=prod
else
	mix compile --warnings-as-errors
endif
release:
	mix release --overwrite
	$(MIX_BUILD_ROOT)/prod/rel/noka/bin/noka$(if $(filter windows,$(system)),.bat,) eval "IO.inspect(:ok = Noka.Wire.finish(struct(Noka.Wire)))"
dev: export NOKA_WEB=1
dev:
	mix deps.get --check-locked
	mix run serve.exs
fmt:
	mix format --check-formatted
lint:
	mix compile --warnings-as-errors
	mix credo --strict
	mix dialyzer
ifeq ($(web),1)
	mix sobelow --strict --summary --router web/server.ex --exit
endif
test:
	mix test --warnings-as-errors
conformance:
	mix test test/parity_test.exs --warnings-as-errors
bench:
	MIX_ENV=prod mix compile --warnings-as-errors
	MIX_ENV=prod mix run --no-compile bench/latency.exs
audit:
	mix hex.audit
	osv-scanner scan source -L mix.lock
sbom:
	syft dir:. --source-name noka-elixir --source-version 1.0.1 --exclude "./target/**" --exclude "./_build/**" --exclude "./deps/**" -o cyclonedx-json=../elixir.cdx.json
