# Capability doc — slipway

- **Server:** slipway 0.2.0 (`ai.qompass/slipway`)
- **Implementation:** rmcp
- **Protocol era:** 2026-07-28
- **Transport:** stdio
- **Surface of record:**
  - The installed server at `/opt/slipway/bin/slipway` (invoked `--config /opt/slipway/config/config.toml` per `/opt/slipway/specs/server.json` and `/opt/slipway/specs/agent-card.json`; gunsmith specs generated from source commit `e0cdca3`)
  - This repo's source at `main` tip `e0cdca3`
- **Evidence rule:** every claim below traces to a live probe of the installed server (2026-12-11) or to source in this tree — file named where it matters.
  - Probe basis: **live** — `server/discover`, `tools/list`, and `resources/list` answered; no action tool was called during probing.
  - `prompts/list` and `resources/templates/list` returned `-32601 method not found` (no handler), which is itself evidence recorded in §2 and §4.
- **Scope:** this doc is descriptive and prescriptive only; it changes no code.

---

## Format spec — the fixed section set for every fleet capability doc

- Every fleet MCP server carries one capability doc in its repo's docs, following this exact section set, in this order:
  - **0. Header**
    - Server name, version, registry name, implementation, protocol era, transport
    - The surface of record (installed binary / card / specs) and the date of the probe the doc rests on
    - Example:
    ```markdown
    # Capability doc — slipway

    - **Server:** slipway 0.2.0 (`ai.qompass/slipway`)
    - **Implementation:** rmcp
    - **Protocol era:** 2026-07-28
    - **Transport:** stdio
    - **Surface of record:** the installed server at `/opt/slipway/bin/slipway` (probe date 2026-12-11)
    ```
  - **1. Instructions**
    - The server's `instructions` string, drafted to the surveyed pattern (see the fleet instructions survey)
    - First line ≤ 250 chars carrying the key rule (some clients show only the first 250 chars of a deferred server's first line)
    - Call rules paired with skip rules
    - Failure behaviour stated
    - Total ≤ 2,048 chars (the known client truncation ceiling)
    - The doc prints the string verbatim and its two counts
    - Example (excerpt — the string as entered, first and last lines shown):
    ```json
    "instructions": "Use slipway only for the Owner's own configured Android apps: inspect, verify, and certify before you sign or release, and never sign or release a hash that a failed gate has marked ineligible.\n…\nRead every refusal by name — artifact_ineligible, manifest_hash_mismatch, verification_failed, target_out_of_scope — and stop: a failed gate is recorded and marks its hash ineligible; never retry a signing or route around a gate."
    ```
  - **2. Capability declarations**
    - Field by field, alphabetical (completions, experimental, extensions, logging, prompts, resources, tools)
    - Current declaration (from a live discover/probe or the code)
    - Recommended declaration
    - The behaviour that backs it — or why it stays undeclared
    - No recommended declaration without the behaviour that backs it
    - Example (one field, entered as slipway enters it):
    ```json
    "resources": {}
    ```
    - Example (the field's doc entry):
    ```markdown
    - **Current:** declared `{}`
    - **Recommended:** keep `{}`
    - **Why:** `list_resources` returns exactly one resource and `read_resource` renders it from live state; no `subscribe` (no update notifications exist) and no `listChanged` (the list is static per build).
    ```
  - **3. Per-tool annotations**
    - A table over *every* tool from a live `tools/list`
    - The four hints (readOnly, destructive, idempotent, openWorld)
    - Current value (or "unset → spec default") and recommended value
    - Each justified by what the tool does in code
    - The meaning of each hint, with its spec citation
    - Example (one tool's row, and the profile it comes from):
    ```markdown
    | slipway_sign | F | T | F | F | Consumes the manifest nonce before dispatch; creates the signed artifact whose hash becomes release-eligible. |
    ```
    ```json
    "annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false }
    ```
  - **4. Completions candidates**
    - Which prompt arguments / resource-template variables should complete, and from which server-held set
    - If no surface exists where completions apply, the doc says so plainly, with the evidence
    - Example (the exchange a candidate would serve):
    ```json
    → { "method": "completion/complete",
        "params": {
          "ref": { "type": "ref/prompt", "name": "release-order" },
          "argument": { "name": "project", "value": "light-" } } }

    ← { "result": { "completion": {
          "values": ["light-show"],
          "total": 1, "hasMore": false } } }
    ```
    - Example (the no-surface verdict, as slipway's doc states it):
    ```markdown
    - **Verdict: none.** Live probes return `-32601 method not found` for both `prompts/list` and `resources/templates/list`, and the single resource is a fixed URI with no template variables — there is no argument surface a `completion/complete` handler could serve.
    ```
  - **5. Structured-output candidates**
    - Which tools should declare `outputSchema` and return `structuredContent` (schema shape sketched for the top candidates)
    - Which stay text, and why
    - Example (one candidate's declaration):
    ```json
    "outputSchema": { "type": "object", "properties": { "verdict": { "type": "string" }, "record": { "type": "string" } }, "required": ["verdict"] }
    ```
  - **6. Gaps summary**
    - The delta between current and recommended, ordered by value
    - The implementation backlog this doc creates
    - Example (one gap entry):
    ```markdown
    - **1. `slipway_verify` is annotated read-only but writes.**
      - Its handler appends a receipt on every call, so a client trusting the hint misjudges a state-changing call.
      - Fix: re-annotate it with the write profile in `tool_list` (`src/server.rs`).
    ```

---

## 1. Instructions

- **Current state: none.**
  - A live `server/discover` against the installed server returns `supportedVersions`, `capabilities`, and `serverInfo` (in `_meta`) — no `instructions`.
  - In source, `get_info` (`src/server.rs`, `impl ServerHandler for SlipwayServer`) builds server info, protocol version, capabilities, and the UI extension only; no instructions are set anywhere in the tree.
- **Counts:** 1,478 chars total; first line 193 chars.
- **Cite:** [MCP schema — `instructions` on the discover/initialize result](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter:**

```json
"instructions": "Use slipway only for the Owner's own configured Android apps: inspect, verify, and certify before you sign or release, and never sign or release a hash that a failed gate has marked ineligible.\nSlipway is the certification gate: it builds, signs, verifies, installs, and release-preps configured projects (ids like light-show, ontrack) behind measured gates, and every action appends to the receipt log — status is a function of receipts, never of the tree alone.\nOrder matters: slipway_status, slipway_toolchain, and slipway_inspect first; slipway_build (outputs are unsigned by construction); slipway_verify; slipway_certify for the channel; the device rung on the emulator only (slipway_install, slipway_device_open, slipway_device_verify, slipway_device_close); slipway_drive_app for the scripted in-app QA scenario.\nSign only with slipway_sign under a fresh, single-use, Owner-signed manifest naming the exact artifact hash, and only after it verifies; slipway_release then assembles the submission bundle — submission itself is the Owner's act and is never performed by slipway.\nIf the project is not configured in slipway, the target is a physical device, or the task is not an Android build/certify/release task, do not call slipway at all.\nRead every refusal by name — artifact_ineligible, manifest_hash_mismatch, verification_failed, target_out_of_scope — and stop: a failed gate is recorded and marks its hash ineligible; never retry a signing or route around a gate."
```

- **Drafting notes** — each rule forced by the live surface or source:
  - The eligibility rule is load-bearing in code: `slipway_sign` refuses a receipt-ineligible hash (`src/signing.rs`, gate 3, `artifact_ineligible`), and `slipway_verify` checks the same gate.
  - The emulator-only rule is enforced, not advisory: `check_emulator_target` (`src/tools.rs`) refuses any serial not starting `emulator-` with `target_out_of_scope`.
  - The no-submission rule is the server's own constitution: `src/release.rs` states slipway ends at the bundle — "no portal submission, no uploads, ever" — and `slipway_release_check` lists portal submission under what is still owed by the Owner.
  - The receipt rule comes from `src/tools.rs`'s module doc: "Every action appends its `slipway.receipt` v1 line before returning — receipts are memory; a failure is a receipt too."

## 2. Capability declarations

- **Source:** the live `server/discover` result (installed server, 2026-12-11).
- **Current declarations, as returned:**

```json
"capabilities": {
  "extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } },
  "resources": {},
  "tools": {}
}
```

- **Net:**
  - The declared set is already honest.
  - The only capability-class gaps are not in this object at all — the missing `instructions` (§1) and the absent `prompts/list` / `resources/templates/list` handlers behind the (correctly) undeclared prompts capability (§4).

### completions

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - No surface exists for completions to attach to: live `prompts/list` and `resources/templates/list` both return `-32601 method not found` (see §4).
  - Declaring it would promise a handler with nothing to complete.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (only if a surface existed — slipway enters nothing):

```json
"completions": {}
```

### experimental

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server offers no experimental, non-standard capability.
  - Everything it does is in the era's core surface or the one declared extension.
- **Cite:** [MCP schema — `experimental` capability map](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter** (slipway enters nothing):

```json
"experimental": {}
```

### extensions

- **Current:** `io.modelcontextprotocol/ui` with `mimeTypes: ["text/html;profile=mcp-app"]`
- **Recommended:** keep, unchanged
- **Why:**
  - Backed in code: `src/app.rs` serves the certification dashboard as the `ui://slipway/certification-dashboard` resource (`DASHBOARD_URI`, `UI_EXTENSION_ID`).
  - `slipway_status`'s tool definition carries the `_meta.ui.resourceUri` link (SEP-1865), set in `tool_list` (`src/server.rs`).
  - Verified live: the extension is in the discover result, the resource is in `resources/list`, and the link is on the tool.
- **Cite:** [MCP — Extensions overview](https://modelcontextprotocol.io/extensions/overview)
- **What you enter:**

```json
"extensions": { "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] } }
```

### logging

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server emits no `notifications/message`; its diagnostics go to stderr / the receipt log, not the protocol logging surface.
  - Logging is also deprecated in the 2026-07-28 era.
  - Nothing to declare.
- **Cite:** [MCP — Logging](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/logging)
- **What you enter** (slipway enters nothing):

```json
"logging": {}
```

### prompts

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server defines no prompts, and implements no `list_prompts` handler — a live `prompts/list` returns `-32601 method not found`, not an empty list.
  - Its guidance to callers belongs in `instructions` (§1), not in prompt templates it does not have.
  - The `-32601` answer (rather than `[]`) is recorded as the minor gap 5 in §6: it is consistent with the undeclared capability, but an empty-list handler would be the cleaner no-surface answer.
- **Cite:** [MCP — Prompts](https://modelcontextprotocol.io/specification/2026-07-28/server/prompts)
- **What you enter** (slipway enters nothing):

```json
"prompts": { "listChanged": false }
```

### resources

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: `list_resources` returns exactly one resource (the certification dashboard) and `read_resource` renders it from live state (`src/server.rs`, `src/app.rs`); any other URI is a typed refusal (`unknown resource`).
  - No `subscribe` — no resource-update notifications exist.
  - No `listChanged` — the list is one static entry per build; both flags correctly absent.
  - There is no `list_resource_templates` handler (live probe: `-32601`), correctly so — the single resource is a fixed URI with no template variables.
- **Cite:** [MCP — Resources](https://modelcontextprotocol.io/specification/2026-07-28/server/resources)
- **What you enter:**

```json
"resources": {}
```

### tools

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: 15 tools served from compiled-in definitions (`tool_list()` in `src/server.rs`).
  - No `listChanged` — the tool list cannot change within a build, so the flag's absence is accurate.
- **Cite:** [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter:**

```json
"tools": {}
```

## 3. Per-tool annotations

- **Source:** live `tools/list` against the installed server — **15 tools**, and every one carries all four hints explicitly; slipway sets annotations from birth via the `tool()` helper in `src/server.rs` (which always sets `openWorldHint: false`).
- **In source:** annotations are per-tool arguments to `tool(name, description, schema, read_only, destructive, idempotent)` in `tool_list` (`src/server.rs`) — there is no blanket helper, so every correction below is a one-line change.
- **Defaults:** "spec default" never applies to the current values, because nothing is unset.
- **Cite:** [MCP — Tools (annotations)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter — the read profile:**

```json
"annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
```

- **What you enter — the write profile:**

```json
"annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false }
```

- **What you enter — the destructive-write profile** (slipway_sign's current profile; the §6 gap-4 fix extends it to two more tools):

```json
"annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false }
```

- **What each hint means** (spec wording, [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)):
  - **`readOnlyHint`** — if true, the tool does not modify its environment.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`destructiveHint`** — if true, the tool may perform destructive updates to its environment; if false, the tool performs only additive updates.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`idempotentHint`** — if true, calling the tool repeatedly with the same arguments will have no additional effect on its environment.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`openWorldHint`** — if true, the tool may interact with an "open world" of external entities; if false, the tool's domain of interaction is closed.
    - The schema's own example: the world of a web search tool is open, whereas that of a memory tool is not.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **Standing caveat (the schema's own note):** all annotation properties are *hints* — they are not guaranteed to faithfully describe tool behaviour, and clients should never make tool-use decisions based on annotations received from untrusted servers.
    - Cite: [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

### Reads

- **Verdict:** the read profile is correct for five of the six read-annotated tools.
- **The exception** is this section's real finding — see the bolded row.

| Tool | readOnly | destructive | idempotent | openWorld | Justification (from source) |
|---|---|---|---|---|---|
| slipway_status | T | F | T | F | Summarises config + the receipt log (`receipt::summarize`, read-only) in `src/tools.rs`; changes nothing. Also carries the dashboard `_meta.ui` link (not an annotation concern). Keep current. |
| slipway_toolchain | T | F | T | F | Runs version probes over build-tools / apksigner / aapt2 / adb / bundletool / keytool and lists devices (`android::toolchain_census`); no writes. Keep current. |
| slipway_inspect | T | F | T | F | Pure read of one artifact: sha256, entry census, alignment table, manifest and signature facts (`src/tools.rs::inspect`). Keep current. |
| slipway_verify | **T → F** | F | **T → F** | F | Its own description says "Appends a verify receipt", and the handler does exactly that (`receipt::append` in `src/tools.rs::verify`) — a call modifies the receipt log, so it is not read-only. Not idempotent either: a repeat call appends a second receipt, and a failed verify's receipt is exactly the record `is_ineligible` later reads. Destructive stays F: the append is additive. |
| slipway_release_check | T | F | T | F | Reads certification records on disk + receipt summary; the "owed" list is computed, nothing is written. Keep current. |
| slipway_bundle_check | T | F | T | F | Re-hashes every file in a bundle against its manifest and the cited certification record (`release::check`); no receipt, no writes. Keep current. |

### Writes and consequential tools

- **Verdict:** the write profile is right for six of the nine; `slipway_sign`'s destructive T is correct and load-bearing.
- **Per-tool, from source — not a blanket flavour judgement:** `slipway_release` *sounds* irreversible but is additive in code (below), while two quieter tools do overwrite or delete.

| Tool | readOnly | destructive | idempotent | openWorld | Justification (from source) |
|---|---|---|---|---|---|
| slipway_certify | F | F | F | F | Writes a new timestamped certification record + a receipt (`src/tools.rs::certify_tool`); additive records, nothing overwritten or deleted. Not idempotent: each call issues a fresh record. Keep current. |
| slipway_build | F | F | F | F | Runs the project's pinned build command and receipts the outputs (`src/tools.rs::build`). The outputs are regenerated build artifacts gated as unsigned-by-construction; no stored record or prior artifact of record is deleted. Keep current. |
| slipway_install | F | **F → T** | F | F | Runs `adb install -r` (`src/tools.rs::install`): the `-r` reinstall replaces the package already installed on the emulator — an overwrite of existing state, the spec's destructive case. Not idempotent in effect history: every call receipts. |
| slipway_device_open | F | F | F | F | Creates a new session file under the sessions dir + a receipt; the artifact is resolved from slipway's own receipts, never a free path. Additive. Keep current. |
| slipway_device_verify | F | F | F | F | Launches the session's app on the emulator (monkey dispatch), checks installed / alive / no fatal crash, appends a receipt. It acts on the device but overwrites and deletes nothing. Keep current. |
| slipway_device_close | F | **F → T** | F | F | Deletes the session file outright (`std::fs::remove_file` in `src/tools.rs::device_close`) before receipting — a deletion is the clearest destructive update. Idempotent stays F: a repeat call is a named refusal (`session_not_found`), which the caller must see. |
| slipway_drive_app | F | F | F | F | Connects as a client to the project's in-app MCP server, runs its scripted QA scenario, and receipts the transcript (`src/server.rs`, `src/client.rs`). The scenario mutates in-app state by design (that is the test), but slipway itself overwrites and deletes nothing. Keep current. |
| slipway_sign | F | T | F | F | Correct as annotated — the surface's one honestly destructive tool. In `src/signing.rs`: the manifest nonce is consumed *before* dispatch (single-use, irreversible), and the signed output (a new `.signed.apk` / `.signed.aab`) changes the hash's release eligibility once verified. Not idempotent: a second call with the same manifest is refused (nonce already consumed). Keep current. |
| slipway_release | F | F | F | F | Keep current — despite the name. `release::assemble` creates a *new* timestamped bundle directory and copies the artifact, certification record, receipts, and notes into it; originals are untouched, and submission is never performed. Additive, not destructive. |

- **openWorld F is correct for all 15:** slipway interacts only with its configured projects, its own state dirs (receipts, certifications, sessions, bundles, nonces), the local Android toolchain, the local emulator, and the configured projects' in-app MCP servers — a closed domain throughout.

## 4. Completions candidates

- **Verdict: none — plainly, with the evidence.**
- **Why:**
  - Completions attach to prompt arguments and resource-template variables.
  - Live probes of the installed server return `-32601 method not found` for both `prompts/list` and `resources/templates/list` — there are no handlers, let alone surfaces.
  - The single resource is a fixed URI (`ui://slipway/certification-dashboard`) with no template variables.
  - There is no argument surface a `completion/complete` handler could serve, so the `completions` capability stays undeclared (§2).
- **The near-misses worth recording:**
  - Several *tool* arguments are chosen from server-held sets: `project` (the configured project ids), `channel` (`google-play` / `fdroid`), `session_id` (open device sessions), and `artifact_hash` (hashes in the receipt log).
  - But completions do not apply to tool arguments — only to prompt arguments and resource-template variables.
  - If slipway ever grows prompts (e.g. a "release-order" prompt taking a project argument), that argument becomes the first real candidate, completing from the configured project list.
  - Until then: nothing to build.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (the exchange shape, for when a surface exists — slipway serves none today):

```json
→ { "method": "completion/complete",
    "params": {
      "ref": { "type": "ref/prompt", "name": "release-order" },
      "argument": { "name": "project", "value": "light-" } } }

← { "result": { "completion": {
      "values": ["light-show"],
      "total": 1, "hasMore": false } } }
```

## 5. Structured-output candidates

- **The finding inverts bloch's:**
  - No tool declares an `outputSchema`, and no *success* returns `structuredContent`.
  - *Error* results do: `err_json` (`src/server.rs`) sets `structured_content = { "error": { "code", "message" } }` on every failure, while `ok_json` returns the same JSON value as pretty-printed text only.
- **Verified in source:** `ok_json` builds `CallToolResult::success` with a single text content block and never sets `structured_content`; no tool in the live `tools/list` carries `outputSchema`.
- **Recommendation:** return `structuredContent` from `ok_json` (the value is already JSON) and declare `outputSchema` for the top candidates — the verdict-bearing tools are exactly where clients need machine shape, because a certification verdict is a gate other tools and agents branch on.
- **Cite:** [MCP — Tools (`outputSchema` / `structuredContent`)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

- **Candidate 1 — slipway_certify** (the verdict is the product)
  - Shape from `certify::certify`'s record as returned by `certify_tool`, plus the `record` path it adds.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "channel": { "type": "string" }, "verdict": { "type": "string" }, "artifact": { "type": "object", "properties": { "sha256": { "type": "string" } } }, "gates": { "type": "array", "items": { "type": "object", "properties": { "gate": { "type": "string" }, "result": { "type": "string" }, "detail": { "type": "string" } } } }, "record": { "type": "string" } }, "required": ["verdict", "gates"] }
```

- **Candidate 2 — slipway_status** (the dashboard's backing tool; every session starts here)
  - Shape exactly as built in `src/tools.rs::status`.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "server": { "type": "string" }, "version": { "type": "string" }, "state_dir": { "type": "string" }, "projects": { "type": "array", "items": { "type": "object", "properties": { "id": { "type": "string" }, "package": { "type": "string" } } } }, "receipts": { "type": "object" } }, "required": ["server", "projects", "receipts"] }
```

- **Candidate 3 — slipway_verify** (callers branch on `verdict` + the two gate results)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "artifact": { "type": "string" }, "sha256": { "type": "string" }, "signature": { "type": "object", "properties": { "state": { "type": "string" }, "signer_sha256": { "type": ["string", "null"] } } }, "gates": { "type": "array" }, "verdict": { "type": "string" } }, "required": ["sha256", "verdict"] }
```

- **Candidate 4 — slipway_sign** (the receipt: signed path + new hash + consumed nonce)
  - Shape exactly as returned by `signing::sign`.
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "signed_artifact": { "type": "string" }, "output_hash": { "type": "string" }, "signer_fingerprint": { "type": ["string", "null"] }, "channel": { "type": "string" }, "nonce_consumed": { "type": "string" } }, "required": ["signed_artifact", "output_hash", "nonce_consumed"] }
```

- **Candidate 5 — slipway_bundle_check** (a boolean validity verdict with a problem list)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "bundle_dir": { "type": "string" }, "files_checked": { "type": "array", "items": { "type": "string" } }, "problems": { "type": "array", "items": { "type": "string" } }, "valid": { "type": "boolean" }, "verdict": { "type": "string" } }, "required": ["valid", "problems"] }
```

- **The remaining tools** (toolchain, inspect, release_check, build, install, device_open / verify / close, drive_app, release):
  - Follow the same pattern at lower urgency — their returns are already single JSON values in source (`src/tools.rs` handlers), so each schema can be pinned from the handler's `json!` shape at implementation time.
- **What stays text: nothing needs to stay *only* text on success.**
  - Every success payload is already a JSON value rendered as text; the text rendering can stay as the human-readable mirror once `structuredContent` is added.
  - **Error results keep their current shape, deliberately:**
    - Failures already return `structuredContent` as `{ "error": { "code", "message" } }` plus the `isError` flag — the machine-readable part already exists, and `outputSchema` does not govern error results.

## 6. Gaps summary — the backlog this doc creates, ordered by value

- **1. `slipway_verify` is annotated read-only and idempotent, but it writes.**
  - Its handler appends a receipt on every call (`src/tools.rs::verify`), and a failed verify's receipt is the very record that later marks a hash ineligible — so a "read" can change an artifact's signing future.
  - A client that auto-approves read-only, idempotent tools will wave through a state-changing call on the certification gate.
  - Fix: re-annotate `slipway_verify` with the write profile (F / F / F / F) in `tool_list` (`src/server.rs`). One line, no behaviour change.
- **2. No `instructions`.**
  - Every client session currently meets a build/sign/release server as a bare tool list, and the non-obvious rules (gate order, eligibility, emulator-only, manifest-gated signing, submission-is-the-Owner's) are exactly what the field exists to carry.
  - Fix: set the §1 string in `get_info`. One string, no surface change.
- **3. `outputSchema` declared on 0 of 15 tools, and successes return no `structuredContent` — while errors already do.**
  - The inversion is the tell: the failure shape is machine-readable and the verdict shape is not, on a server whose verdicts other agents branch on.
  - Fix: set `structured_content` in `ok_json` and declare schemas, certify / status / verify first (§5). The payloads are already JSON values in source.
- **4. Two destructive effects are annotated non-destructive.**
  - `slipway_install` (`adb install -r` replaces the installed package) and `slipway_device_close` (deletes the session file) carry destructiveHint F, while `slipway_sign`'s T shows the profile exists and is used where it is obvious.
  - Fix: flip destructiveHint to T for both in `tool_list`, per §3. (`slipway_release`, the tool that sounds most irreversible, is verified additive in source and stays F.)
- **5. `prompts/list` and `resources/templates/list` answer `-32601 method not found` instead of an empty list.**
  - Consistent with the undeclared capabilities, and no client acting on the declarations is harmed — but an empty-list handler is the cleaner no-surface answer and removes a probe-visible rough edge.
  - Fix: add the two handlers returning empty lists, or leave and accept; lowest value in this doc.
- **Everything else probed needs no work:**
  - The capability declarations (including the UI extension)
  - The remaining 12 tools' annotations, including `slipway_sign`'s destructive T and `slipway_release`'s F
  - The absence of completions and prompts
