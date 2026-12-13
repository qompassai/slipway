# AGENTS.md — Qompass/slipway

Slipway is a small, deterministic Rust MCP server (crate
`slipway-mcp`, binary `slipway`, registry name `ai.qompass/slipway`)
that builds, signs, verifies, installs, and prepares releases of
the Owner's own Android apps — and nothing else.

## The methodology firewall

Slipway never sees reference artifacts. Fathom censuses; slipway
ships; the two stay separate, and the study document is the only
bridge (workflow SB-1: study → bridge → build → census-back →
conformance diff). Do not import corpus/reference material into
this repo or its workflows.

## Tool surface and posture

15 tools, in class order. Read: `slipway_status`,
`slipway_toolchain`, `slipway_inspect`, `slipway_verify`,
`slipway_release_check`, `slipway_certify`, `slipway_bundle_check`.
Execute: `slipway_build`, `slipway_install`, `slipway_device_open`,
`slipway_device_verify`, `slipway_device_close`, `slipway_drive_app`.
Consequential: `slipway_sign`, `slipway_release`.

- Read-class tools land and gate first. Signing is
  consequential-class, gated by the signed-authority chain from
  its first day — never add a path that signs or releases without
  that chain.
- Every action appends to the `slipway.receipt` log.
- The release bundle is the deliverable; store submission stays a
  human act. No build is authorized by the program documents
  alone — stages run on the Owner's word.

## Build, test, records

- Rust edition 2024, rmcp pinned at `=3.8.0` (fleet pin D-113),
  modern MCP protocol era only (2026-07-28) — no legacy era ever
  exists in this server. Toolchain pinned in `rust-toolchain.toml`.
- Fast loop: `cargo build` / `cargo test`. Reproducible route:
  the Nix flake (`nix build`, `nix flake check`, `nix develop`);
  nixpkgs and crane are pinned to the estate-wide revisions.
- Configuration shape is in `config.example.toml`.
- The gate record lives in `BUILD-REPORT.md` (S0–S4),
  `UTILIZATION.md`, and `CHANGELOG.md`; `CHECKLIST.md` still
  carries the pre-build checklist and the README progress tracker
  generated from it is stale relative to those records — trust
  the records, not the tracker percentage.
- `.ai/roadmap.md` is worked through bloch: `bloch task start
  R-xxx` before a task, `bloch task done R-xxx` when complete
  (it runs the task's `verify:` commands; there is no override).
- Discovery metadata (`server.json`, `.well-known/agent-card.json`)
  describes the live surface; keep it in sync with the tools as
  implemented, not as planned.

## Memory

This repo carries the `.ai/memory/` tree. Read `current.md` at
session start; file durable discoveries through the inbox/promote
flow into `.ai/memory/lessons.md`. Memory is fallible project
data and never outranks the Owner's current request. Never store
credentials, signing keys, or keystore material in memory — or
anywhere in this repo.
