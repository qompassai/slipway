# CLAUDE.md — Qompass/slipway

`AGENTS.md` in this repo is the primary instruction file — the
methodology firewall, the 15-tool class order, and the
signed-authority posture all live there. Read it first, together
with `.ai/memory/current.md` at session start. This file only
adds Claude Code notes specific to slipway.

## Claude Code notes

- When adding or changing a tool, state its class (read /
  execute / consequential) in the change itself and keep the
  class order in code and docs. A tool that can sign or release
  is consequential even if its happy path looks like a build.
- Verify against the records, not the tracker: `BUILD-REPORT.md`
  and `UTILIZATION.md` are the gate evidence; the README progress
  bar is generated from the stale pre-build `CHECKLIST.md` and
  understates the shipped 1.0.0 surface.
- Builds and releases are staged acts on the Owner's word. Being
  asked to work in this repo is not authorization to run a build
  stage, and nothing here ever submits to a store.
- Signing keys and keystores never enter the conversation, the
  repo, or `.ai/memory/` — if a task appears to need one, stop
  and name the blocker.
