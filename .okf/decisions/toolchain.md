---
type: decision
title: Toolchain decisions
description: Which tools advent2026 uses, at which version, and why.
tags: [toolchain, rust, quality-gate]
timestamp: '2026-12-01T23:01:20Z'
---

# Toolchain decisions

| Tool | Version | Why |
|---|---|---|
| rust | 1.100.1 (`.tool-versions`, MSRV, edition 2024) | Current stable at scaffold time; one pin shared by `.tool-versions`, `Cargo.toml`, CI matrix, and devcontainer. |
| rustfmt | ships with the rust toolchain | One standard format; `make fmt` applies it. |
| clippy (pedantic) | ships with the rust toolchain | Pedantic catches API-design and idiom issues `clippy::all` misses; a few justified `#[allow]`s are cheaper than the bugs it prevents. |
| cargo-deny | not pinned — `cargo install` | One tool for licenses, banned/duplicate crates, advisories, and source allow-listing. |
| cargo-audit | not pinned — `cargo install` | Dedicated RustSec client; runs with `cargo deny check advisories` in `bin/security-scan` as belt and suspenders. |
| cargo-watch | not pinned — `cargo install` | Rebuild/retest on save behind `make watch`. |
| rustdoc (warnings as errors) | ships with the rust toolchain | `RUSTDOCFLAGS="-D warnings"` stops doc debt from piling up. |
| miri | not used | Opted out: no unsafe code; it is slow. |
| betterleaks | not pinned — installed outside `.tool-versions` | Secrets scan behind `make betterleaks`, also run first by `bin/security-scan`. |
| Dependabot | GitHub-side | Weekly dependency-update PRs for cargo, GitHub Actions, and the devcontainer. |
