//! The MCP Apps surface (SEP-1865, `io.modelcontextprotocol/ui`).
//!
//! One read-only App: the certification gate dashboard. The
//! server advertises the Apps extension in its capabilities,
//! declares the dashboard as an ordinary `ui://` resource
//! carrying the Apps MIME type, and links it from
//! `slipway_status` via the tool's `_meta.ui.resourceUri`. The
//! HTML is a single self-contained file (no external origins —
//! the resource's `_meta.ui.csp` allows none) rendered at read
//! time from a fresh snapshot: `slipway_status`,
//! `slipway_toolchain`, and the latest persisted
//! `slipway_certify` record per project + channel, with its
//! measured per-gate pass/fail results.
//!
//! The read's cost bound: a resource read never runs
//! `slipway_certify` (which writes a certification record and a
//! receipt), never builds, and never signs. It renders the
//! certification records already on disk, the receipt-derived
//! status, and the toolchain version probes.
//!
//! Graceful degradation is structural, not a fallback path:
//! `slipway_status` keeps returning its complete result as
//! ordinary text whether or not the client declared the
//! extension. The App is an enhancement for hosts that render
//! it, never the only path to the data.

use rmcp::model::{MetaObject, Resource};
use serde_json::{Map, Value, json};

use crate::config::Config;
use crate::model::Failure;
use crate::tools;

/// The Apps extension identifier (SEP-1865).
pub const UI_EXTENSION_ID: &str = "io.modelcontextprotocol/ui";

/// The one Apps resource this server serves.
pub const DASHBOARD_URI: &str = "ui://slipway/certification-dashboard";

/// The Apps profile MIME type the dashboard is served as.
pub const APP_MIME_TYPE: &str = "text/html;profile=mcp-app";

/// The settings object advertised for the extension: the MIME
/// types this server can serve as Apps.
pub fn extension_settings() -> Map<String, Value> {
    let mut settings = Map::new();
    settings.insert(
        "mimeTypes".to_string(),
        json!(["text/html;profile=mcp-app"]),
    );
    settings
}

/// The resource-level `_meta` for the dashboard: the Apps `ui`
/// object. The page is fully self-contained, so the CSP allows
/// no external origins of any kind and no host permissions are
/// requested.
pub fn resource_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert(
        "ui".to_string(),
        json!({
            "csp": {
                "connectDomains": [],
                "resourceDomains": [],
                "frameDomains": [],
                "baseUriDomains": [],
            },
            "permissions": {},
        }),
    );
    meta
}

/// The tool-level `_meta` linking a tool to its App resource.
pub fn tool_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert("ui".to_string(), json!({"resourceUri": DASHBOARD_URI}));
    meta
}

/// The dashboard as a listable resource.
pub fn dashboard_resource() -> Resource {
    let mut resource = Resource::new(DASHBOARD_URI, "certification-dashboard");
    resource.title = Some("Certification gate dashboard".to_string());
    resource.description = Some(
        "Slipway's measured certification gates rendered as an MCP App: the \
         latest slipway_certify record per project and channel with pass/fail \
         per gate, the receipt-derived server status, and the Android \
         toolchain census. The same data is available as ordinary text from \
         the slipway_status, slipway_certify, and slipway_toolchain tools."
            .to_string(),
    );
    resource.mime_type = Some(APP_MIME_TYPE.to_string());
    resource.meta = Some(resource_ui_meta());
    resource
}

/// The latest persisted certification record per
/// (project, channel), full gate list included. Records are
/// the JSON files `slipway_certify` writes under the state
/// dir's certifications directory; the newest `issued` stamp
/// per pair wins.
fn latest_certifications(config: &Config) -> Vec<Value> {
    let mut latest: Map<String, Value> = Map::new();
    if let Ok(read) = std::fs::read_dir(config.certifications_dir()) {
        for entry in read.flatten() {
            let Ok(text) = std::fs::read_to_string(entry.path()) else {
                continue;
            };
            let Ok(value) = serde_json::from_str::<Value>(&text) else {
                continue;
            };
            let (Some(project), Some(channel)) =
                (value["project"].as_str(), value["channel"].as_str())
            else {
                continue;
            };
            let key = format!("{project}:{channel}");
            let issued = value["issued"].as_str().unwrap_or("").to_string();
            let stale = latest
                .get(&key)
                .and_then(|v| v["issued"].as_str())
                .is_some_and(|prev| prev > issued.as_str());
            if !stale {
                latest.insert(key, value);
            }
        }
    }
    let mut records: Vec<Value> = latest.into_values().collect();
    records.sort_by(|a, b| {
        let pa = a["project"].as_str().unwrap_or("");
        let pb = b["project"].as_str().unwrap_or("");
        pa.cmp(pb).then_with(|| {
            a["channel"]
                .as_str()
                .unwrap_or("")
                .cmp(b["channel"].as_str().unwrap_or(""))
        })
    });
    records
}

/// Render the dashboard HTML from a live status + toolchain
/// snapshot and the latest persisted certification records
/// (the bound named in this module's header: no certification
/// run, no build, no signing on a read).
pub fn render_dashboard(config: &Config) -> Result<String, Failure> {
    let status = tools::dispatch(config, "slipway_status", &json!({}))?;
    let toolchain = tools::dispatch(config, "slipway_toolchain", &json!({}))?;
    let payload = json!({
        "status": status,
        "toolchain": toolchain,
        "certifications": latest_certifications(config),
        "generated_by": "slipway certification-dashboard (MCP Apps)",
    });
    Ok(embed_payload(&payload))
}

/// Embed a JSON payload in the page. The payload rides in a
/// `application/json` script block; `<` is escaped so a project
/// name or gate detail string can never close the block early.
fn embed_payload(payload: &Value) -> String {
    let raw = serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string());
    let safe = raw.replace('<', "\\u003c");
    PAGE.replace("__DASHBOARD_PAYLOAD__", &safe)
}

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Slipway — certification gates</title>
<style>
  body { font-family: system-ui, sans-serif; margin: 1rem; color: #1a1a1a; }
  h1 { font-size: 1.15rem; margin: 0 0 .25rem; }
  h2 { font-size: 1rem; margin: 1.1rem 0 .4rem; }
  .sub { color: #555; font-size: .85rem; margin-bottom: .75rem; }
  .chips { display: flex; flex-wrap: wrap; gap: .4rem; margin-bottom: .9rem; }
  .chip { border: 1px solid #bbb; border-radius: 999px; padding: .15rem .6rem; font-size: .8rem; }
  table { border-collapse: collapse; width: 100%; font-size: .85rem; }
  th, td { border-bottom: 1px solid #ddd; text-align: left; padding: .3rem .45rem; vertical-align: top; }
  .result-pass { color: #146c2e; }
  .result-fail { color: #b3261e; }
  .result-owner_action, .result-conditional, .result-unverified { color: #9a6a00; }
  .detail { color: #666; font-size: .78rem; }
  .empty { color: #555; font-size: .85rem; }
</style>
</head>
<body>
<h1>Certification gates</h1>
<div class="sub" id="sub">Loading status…</div>
<div class="chips" id="chips"></div>
<div id="certs"></div>
<h2>Toolchain</h2>
<table>
  <thead><tr><th>Program</th><th>Present</th><th>Version</th></tr></thead>
  <tbody id="probes"></tbody>
</table>
<script type="application/json" id="dashboard-data">__DASHBOARD_PAYLOAD__</script>
<script>
"use strict";
function esc(s) {
  return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
    return {"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"}[c];
  });
}
function render(payload) {
  var status = payload.status || {};
  var receipts = status.receipts || {};
  document.getElementById("sub").textContent =
    "slipway " + (status.version || "") + " · " +
    ((status.projects || []).length) + " projects · " +
    (receipts.receipt_count || 0) + " receipts";
  var chips = document.getElementById("chips");
  chips.innerHTML = "";
  (status.projects || []).forEach(function (p) {
    var span = document.createElement("span");
    span.className = "chip";
    span.textContent = p.id + " — " + (p.package || "");
    chips.appendChild(span);
  });
  var box = document.getElementById("certs");
  box.innerHTML = "";
  var certs = payload.certifications || [];
  if (!certs.length) {
    var empty = document.createElement("div");
    empty.className = "empty";
    empty.textContent = "No certification records on file yet.";
    box.appendChild(empty);
  }
  certs.forEach(function (cert) {
    var h = document.createElement("h2");
    h.textContent = (cert.project || "?") + " · " + (cert.channel || "?") +
      " — " + (cert.verdict || "?") + " (" + (cert.issued || "") + ")";
    box.appendChild(h);
    var table = document.createElement("table");
    var rows = "";
    (cert.gates || []).forEach(function (g) {
      rows += "<tr><td>" + esc(g.gate) + '</td><td class="result-' +
        esc(g.result) + '">' + esc(g.result) + '</td><td class="detail">' +
        esc(g.detail) + "</td></tr>";
    });
    table.innerHTML =
      "<thead><tr><th>Gate</th><th>Result</th><th>Detail</th></tr></thead><tbody>" +
      rows + "</tbody>";
    box.appendChild(table);
  });
  var tbody = document.getElementById("probes");
  tbody.innerHTML = "";
  var toolchain = payload.toolchain || {};
  (toolchain.probes || []).forEach(function (probe) {
    var tr = document.createElement("tr");
    tr.innerHTML = "<td>" + esc(probe.program) + "</td><td>" +
      (probe.present ? "yes" : "no") + "</td><td>" +
      esc(probe.version_line || "") + "</td>";
    tbody.appendChild(tr);
  });
}
var initial = JSON.parse(document.getElementById("dashboard-data").textContent);
render(initial);
// MCP Apps bridge (SEP-1865): when a host renders this page, it
// answers ui/initialize over postMessage; the app may then ask
// the host to call slipway_status and push the fresh result
// back as ui/notifications/tool-result. If no host answers, the
// embedded snapshot above stands — degradation is the default.
(function () {
  if (window.parent === window) return;
  var nextId = 1;
  var pending = {};
  window.addEventListener("message", function (ev) {
    var msg = ev.data;
    if (!msg || msg.jsonrpc !== "2.0") return;
    if (msg.id != null && pending[msg.id]) {
      var done = pending[msg.id];
      delete pending[msg.id];
      done(msg.result);
    } else if (msg.method === "ui/notifications/tool-result") {
      var content = (msg.params && msg.params.content) || [];
      for (var i = 0; i < content.length; i++) {
        if (content[i].type === "text") {
          try {
            var fresh = JSON.parse(content[i].text);
            render({status: fresh, toolchain: initial.toolchain,
                    certifications: initial.certifications});
          } catch (e) { /* keep the embedded snapshot */ }
        }
      }
    }
  });
  function send(method, params) {
    return new Promise(function (resolve) {
      var id = nextId++;
      pending[id] = resolve;
      window.parent.postMessage({jsonrpc: "2.0", id: id, method: method, params: params}, "*");
    });
  }
  send("ui/initialize", {
    protocolVersion: "2026-01-26",
    appInfo: {name: "slipway-certification-dashboard", version: "1"},
    appCapabilities: {}
  }).then(function () {
    return send("tools/call", {name: "slipway_status", arguments: {}});
  }).then(function (result) {
    var content = (result && result.content) || [];
    for (var i = 0; i < content.length; i++) {
      if (content[i].type === "text") {
        try {
          var fresh = JSON.parse(content[i].text);
          render({status: fresh, toolchain: initial.toolchain,
                  certifications: initial.certifications});
        } catch (e) { /* embedded snapshot stands */ }
      }
    }
  }).catch(function () { /* embedded snapshot stands */ });
})();
</script>
</body>
</html>
"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_settings_name_the_apps_mime_type() {
        assert_eq!(
            extension_settings()["mimeTypes"],
            json!(["text/html;profile=mcp-app"])
        );
    }

    #[test]
    fn dashboard_resource_carries_the_apps_shape() {
        let resource = dashboard_resource();
        assert_eq!(resource.uri, DASHBOARD_URI);
        assert_eq!(resource.mime_type.as_deref(), Some(APP_MIME_TYPE));
        let meta = resource.meta.expect("resource meta");
        let ui = &meta["ui"];
        assert_eq!(ui["csp"]["connectDomains"], json!([]));
        assert_eq!(ui["csp"]["resourceDomains"], json!([]));
        assert_eq!(ui["csp"]["frameDomains"], json!([]));
        assert_eq!(ui["csp"]["baseUriDomains"], json!([]));
        assert_eq!(ui["permissions"], json!({}));
    }

    #[test]
    fn payload_cannot_close_the_script_block() {
        let payload = json!({
            "status": {"projects": [{"id": "</script><script>alert(1)</script>"}]},
        });
        let page = embed_payload(&payload);
        // Exactly the template's own two literal closing tags.
        assert_eq!(page.matches("</script>").count(), 2, "{page}");
        assert!(page.contains("\\u003c/script>"));
    }
}
