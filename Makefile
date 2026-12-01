.PHONY: default help clean fmt build test lint security-scan docs ayce
default: ayce

help:  ## self-documenting: every target has a '## comment' printed here
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  make %-16s %s\n", $$1, $$2}'

clean: ## remove build artifacts
	cargo clean

fmt: ## format all sources
	cargo fmt

build: ## compile/build
	cargo build

test: ## run all tests
	cargo test

lint: ## static analysis at the pedantic end
	cargo clippy --all-targets -- -D warnings
	cargo deny check

security-scan: ## secrets scan (betterleaks) + dependency vulnerability scan
	./bin/security-scan

docs: ## build docs, fail on warnings
	RUSTDOCFLAGS="-D warnings" cargo doc --no-deps

ayce: clean fmt build test lint security-scan docs ## all-you-can-eat: full pre-push sweep

.PHONY: watch install-tools

watch: ## rebuild/retest on save (requires cargo-watch)
	cargo watch -x "check --workspace" -x "test --workspace"

install-tools: ## install cargo-deny, cargo-audit, and cargo-watch
	cargo install cargo-deny
	cargo install cargo-audit
	cargo install cargo-watch

.PHONY: betterleaks
betterleaks: ## secrets scan (betterleaks); dated report under docs/betterleaks/
	./bin/secrets-scan

.PHONY: open
open: ## open the repo's website (its origin remote on GitHub) in the default browser
	@url=$$(git remote get-url origin | sed -E 's#^git@([^:]+):#https://\1/#; s#\.git$$##'); \
	echo "opening $$url"; \
	if command -v open >/dev/null 2>&1; then open "$$url"; else xdg-open "$$url"; fi
