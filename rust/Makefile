include ../targets.mk
host := $(shell rustc --print host-tuple)
system := $(if $(findstring windows,$(host)),windows,$(if $(findstring darwin,$(host)),macos,linux))
cpu := $(firstword $(subst -, ,$(host)))
os := $(if $(filter host,$(OS)),$(system),$(OS))
arch := $(if $(filter host,$(ARCH)),$(cpu),$(ARCH))
ifeq ($(arch),wasm32)
ifneq ($(OS)-$(FLAVOR),host-minimal)
$(error wasm32 requires OS=host FLAVOR=minimal)
endif
target := wasm32-unknown-unknown
flags := -p noka --example portable
else
triplet-linux-x86_64 := x86_64-unknown-linux-gnu
triplet-linux-aarch64 := aarch64-unknown-linux-gnu
triplet-macos-aarch64 := aarch64-apple-darwin
triplet-windows-x86_64 := x86_64-pc-windows-msvc
target := $(triplet-$(os)-$(arch))
ifeq ($(target),)
$(error Unsupported OS or ARCH)
endif
flags := $(if $(filter 1,$(industrial)),--features industrial,$(if $(filter 1,$(studio)),--features studio,$(if $(filter 1,$(web)),--features web,)))
endif
ifneq ($(target),$(host))
ifneq ($(filter-out build fmt lint,$(MAKECMDGOALS)),)
$(error Run on a matching native runner)
endif
endif
export RUSTFLAGS := -Funsafe-code -Dwarnings
opts := --locked --target $(target) $(flags) $(if $(filter release,$(PROFILE)),--release,)
build:
	cargo build $(opts)
ifeq ($(PROFILE)-$(target),release-$(host))
	$(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),target)/$(target)/release/noka$(if $(filter windows,$(system)),.exe,) < ../fixtures/review.ndjson
endif
dev:
	cargo run $(opts) --features studio -- serve
fmt:
	cargo fmt --all --check
lint:
	cargo clippy $(opts) --all-targets -- -Dwarnings
test:
	cargo test $(opts)
conformance:
	cargo test $(opts) -p noka --test parity
bench:
	cargo run --locked --release --example latency
audit:
	cargo audit
sbom:
	syft dir:. --source-name noka-rust --source-version 1.0.1 --exclude "./target/**" --exclude "./_build/**" --exclude "./deps/**" -o cyclonedx-json=../rust.cdx.json
