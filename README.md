# jekko-core

Status badge marker: jankurai-badge.

jekko-core, jekko-provider, jekko-store, jekko-runtime, jekko-server split out of the Jekko portal as an independently buildable Rust repository.

This repository is a standalone split-family checkout. It contains repo-local workspace members only; support crates copied from the portal are present under `crates/` so CI does not depend on sibling split repositories. Read [AGENTS.md](AGENTS.md) before editing.

## Quick Start

```bash
just fast
just score
just score-fast
bash ops/ci/jankurai.sh
bash scripts/ci-doctor.sh
bash scripts/ci-local.sh
```

## Target Stack

The target stack is Rust workspace code with shell-based CI parity and Jankurai audit artifacts.

## Primary Owned Surfaces

- jekko-core
- jekko-provider
- jekko-store
- jekko-runtime
- jekko-server

## Workspace Members

- `crates/jekko-core`
- `crates/jekko-jnoccio-boot`
- `crates/jekko-plugin-api`
- `crates/jekko-provider`
- `crates/jekko-runtime`
- `crates/jekko-server`
- `crates/jekko-store`
- `crates/zyal-core`

## Jankurai Score Flow

Jankurai writes `.jankurai/repo-score.{json,md}` first, then mirrors the same score files into `target/jankurai/` and tracked `agent/repo-score.{json,md}`. Score history remains in `.jankurai/` and is mirrored into `target/jankurai/`.
