[![Build and Test](https://github.com/folkengine/advent2026/actions/workflows/ci.yaml/badge.svg)](https://github.com/folkengine/advent2026/actions/workflows/ci.yaml)
[![Contributor Covenant](https://img.shields.io/badge/Contributor%20Covenant-2.0-4baaaa.svg)](CODE_OF_CONDUCT.md)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE-MIT)
[![License: Apache 2.0](https://img.shields.io/badge/license-Apache%202.0-blue?style=flat-square)](LICENSE-APACHE)

---

# advent2026

My solutions to [Advent of Code 2026](https://adventofcode.com/2026), written in Rust as a library crate.

## How to use

```sh
git clone https://github.com/folkengine/advent2026.git
cd advent2026
mise install        # installs the Rust version in .tool-versions
make install-tools  # cargo-deny, cargo-audit, cargo-watch
make ayce           # run everything: clean, fmt, build, test, lint, security-scan, docs
```

Run `make help` for the full target list. Run `make open` to open the repo's GitHub page.

## What's in the box

- **Formatting:** rustfmt (`.rustfmt.toml`) — see [toolchain decisions](.okf/decisions/toolchain.md)
- **Linting:** clippy at pedantic level, set in `Cargo.toml` — see [toolchain decisions](.okf/decisions/toolchain.md)
- **Supply-chain policy:** cargo-deny (`deny.toml`) — see [toolchain decisions](.okf/decisions/toolchain.md)
- **Vulnerability scanning:** cargo-audit plus `cargo deny check advisories`, via `bin/security-scan` — see [toolchain decisions](.okf/decisions/toolchain.md)
- **Testing:** `cargo test` (unit and doc tests) — see [toolchain decisions](.okf/decisions/toolchain.md)
- **Docs:** `cargo doc` with warnings as errors — see [toolchain decisions](.okf/decisions/toolchain.md)
- **Secrets scanning:** betterleaks via `make betterleaks`, with dated reports in `docs/betterleaks/`; `make ayce`, `make security-scan`, and the daily `security.yaml` workflow run it too — see [toolchain decisions](.okf/decisions/toolchain.md)
- **Dependency updates:** Dependabot (`.github/dependabot.yml`) opens weekly update PRs; `make security-scan` does not read Dependabot alerts — see [toolchain decisions](.okf/decisions/toolchain.md)

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
