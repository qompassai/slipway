---
name: ai-mcp-mcp-skill-over-mcp-async-operate-slipway
description: >-
  Operate slipway, the deterministic release MCP for the Owner's
  own Android apps: 15 tools in class order — read
  (slipway_status, toolchain, inspect, verify, release_check,
  certify, bundle_check), execute (build, install, device_open,
  device_verify, device_close, drive_app), consequential (sign,
  release) gated by the signed-authority chain, every action on
  the slipway.receipt log. Use when building, verifying, signing,
  or preparing a release of an estate Android app, or checking
  certification verdicts. Trigger keywords: slipway, release
  MCP, slipway_sign, slipway_release, certify, not_certified,
  receipt log, signed-authority.
compatibility: Requires slipway installed on primo with its Android toolchain resolvable, and a device or emulator only where a device-class tool is called.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: qompass
  content_label: sfw
---

# Slipway — release build/install/sign/bundle/certify

Source of record: primo `~/.GH/Qompass/slipway` (main
`b624da15`, verified 2026-12-02). Census: SERVERS.md §slipway.
**Version drift on record:** the tree's Cargo/`server.json`
read **0.2.0** (dev register) while SERVERS.md records 1.0.0
landed + published (18/0 at cut, main `0932abc` at that time).
Name the surface for every version claim; do not float the
1.0.0 production number onto the dev-register tree.

## Posture

- **Own apps only, nothing else.** Slipway never sees
  reference artifacts: the methodology firewall keeps fathom
  (which censuses) and slipway (which ships) separate; the
  study document is the only bridge (workflow SB-1).
- **Class order is the safety shape.** Read-class tools land
  and gate first; execute-class runs builds/devices;
  consequential-class (`slipway_sign`, `slipway_release`) is
  gated by the signed-authority chain from its first day.
- **Every action appends to the `slipway.receipt` log.** A
  release claim without its receipt lines is unverified.
- **No build is authorized by program documents alone** —
  stages run on the Owner's word. Store submission stays a
  human act; the release bundle is the deliverable.
- Launch is config-gated: `slipway --config <path>`, ≥1
  project required.

## Workflow

1. Read class first: `slipway_status`, `slipway_toolchain`,
   `slipway_inspect` — establish the project and toolchain
   before any execute call.
2. Gate: `slipway_verify`, `slipway_release_check`,
   `slipway_bundle_check`.
3. Certify: `slipway_certify` — the four D-121 verdicts of
   record are `not_certified` solely on Owner-side items;
   report the verdict as returned, never upgrade it.
4. Execute/consequential only on the Owner's word for that
   stage, then read the receipt log back as the evidence.

## Relations

- App-specific publish flows live in their own skills
  (`game-light-show-publish`, `ontrack-release-publish`,
  `release-fdroid-publish`); slipway is the shared release
  machinery underneath them, not a replacement.
- Witness-bundle L2 consumption is pending fathom's witness
  disposition — named partial, do not promise it.

## Guardrails

- Preconditions: the app under work is an estate Android app the task names, the toolchain check has run, and for sign/release the signed-authority chain for that app is in hand before the call — consequential tools never run on an assumed authority.
- Forbidden: signing or releasing an app whose authority chain is not established; shipping a bundle that certify has not passed or has returned not_certified; letting reference artefacts anywhere near slipway — the methodology firewall keeps fathom (which censuses) and slipway (which ships) separate.
- Stop conditions: a verify, bundle_check, or certify verdict fails, or the authority chain does not verify — stop that release branch and name the verdict; a gate verdict is the record, never smoothed.
- Owner-escalation acts: issuing signing authority, and the release act itself beyond the authority granted for the run, are Owner acts, never lane acts.

## Outputs

- Artefacts: the slipway acts of record — build, install, and device verification results, the certification verdict, and, behind the authority chain, the signed release artefact; every action lands on the slipway.receipt log.
- Homes: the calling lane's record home for readings; build and release artefacts land in the destinations the slipway calls name.
- Formats: the slipway tools' own result shapes, with verdicts (certified / not_certified) quoted exactly as returned.
- Verification: a release stands only on a passing certify verdict reconciled against the receipt log; the signed artefact's identity is read back after signing.
- Failure output: the tool's refusal or failing verdict verbatim, naming the stage it failed at.
