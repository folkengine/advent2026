---
type: process
title: Quality gate (make ayce)
description: What each make ayce phase runs, what green means, and the related security checks.
tags: [quality-gate, make, ci, security]
timestamp: '2026-12-01T23:01:20Z'
---

# Quality gate

`make ayce` is the default Makefile target. Green means every phase below exits 0.

| Phase | Runs |
|---|---|
| clean | `cargo clean` |
| fmt | `cargo fmt` |
| build | `cargo build` |
| test | `cargo test` (unit, integration, and doc tests) |
| lint | `cargo clippy --all-targets -- -D warnings`, then `cargo deny check` |
| security-scan | `./bin/security-scan` |
| docs | `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` |

## Security scan

`make security-scan` also runs alone. It calls `bin/security-scan`. That script runs
`bin/secrets-scan` (betterleaks) first, then `cargo audit` and `cargo deny check advisories`.
A found secret or a missing betterleaks fails the gate.
The `security.yaml` workflow runs the same script every day.

`make betterleaks` runs only the secrets scan. It writes a dated, redacted report to
`docs/betterleaks/<YYYY-MM-DD>-betterleaks.json`.

## Dependabot

`.github/dependabot.yml` opens weekly dependency-update PRs. Dependabot alerts are a separate
GitHub repo setting. `make security-scan` does not read those alerts.

## Other targets

`make open` opens the repo's `origin` page in the browser. It is not part of `ayce` or CI.
