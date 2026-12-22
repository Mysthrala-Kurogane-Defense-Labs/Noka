ifeq ($(origin OS),environment)
ifeq ($(OS),Windows_NT)
OS := host
endif
endif
OS ?= host
ARCH ?= host
PROFILE ?= dev
FLAVOR ?= minimal
.DEFAULT_GOAL := build
ifneq ($(words $(OS) $(ARCH) $(PROFILE) $(FLAVOR)),4)
$(error Expected one value per build selector)
endif
ifeq ($(filter host linux windows macos,$(OS)),)
$(error Unsupported OS)
endif
ifeq ($(filter host x86_64 aarch64 wasm32,$(ARCH)),)
$(error Unsupported ARCH)
endif
ifeq ($(filter dev release,$(PROFILE)),)
$(error Unsupported PROFILE)
endif
ifeq ($(filter minimal web local industrial full,$(FLAVOR)),)
$(error Unsupported FLAVOR)
endif
ifneq ($(filter $(FLAVOR),web local full),)
web := 1
else
web := 0
endif
ifeq ($(FLAVOR),industrial)
industrial := 1
else
industrial := 0
endif
ifneq ($(filter $(FLAVOR),web full),)
studio := 1
else
studio := 0
endif
.PHONY: build dev fmt lint test conformance bench audit sbom ci
ci: fmt lint test conformance audit sbom
