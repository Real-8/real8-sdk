# SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
# SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
# SPDX-FileCopyrightText: Copyright Contributors to the Real8:SDK
# SPDX-License-Identifier: Apache-2.0

# Makefile - real8-sdk (lib repo).
SHELL := /bin/bash
CARGO ?= cargo
GROUPNAME := real8
RELEASE ?=

.PHONY: help build test lint tag clean

help: ## Show this help
	@echo "real8-sdk (SDK/lib)"
	@grep -E '^[a-z-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-12s\033[0m %s\n", $$1, $$2}'

build: ## Build the workspace
	@$(CARGO) build --workspace $(RELEASE)

test: ## Run every workspace test suite
	@$(CARGO) test --workspace $(RELEASE)

lint: ## cargo fmt --all -- --check
	@$(CARGO) fmt --all -- --check

tag: ## Print this SDK's pin tag
	@v=$$(awk -F'"' '/^version = /{print $$2; exit}' facade/Cargo.toml); echo "$(GROUPNAME)-v$$v"

clean: ## cargo clean
	@$(CARGO) clean
