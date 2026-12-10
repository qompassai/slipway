//! The MCP Apps surface's protocol proof (SEP-1865).
//!
//! A scripted client drives the real binary over stdio through
//! two sessions against a fixture state tree holding one
//! persisted certification record:
//! - Session A declares `io.modelcontextprotocol/ui` in its
//!   client capabilities: discover must advertise the extension
//!   back, the dashboard must be listable and readable as a
//!   `ui://` resource with the Apps MIME type, and
//!   `slipway_status` must carry the `_meta.ui.resourceUri` link
//!   on its tools/list definition.
//! - Session B withholds the extension: `slipway_status` must
//!   return byte-identical text — the App is an enhancement,
//!   never the only path.
//!
//! Both sessions share ONE fixture tree, so the status text
//! (which embeds the tree's paths) is comparable byte-for-byte;
//! the only variable is the client's declared capabilities.
//!
//! Plus adversarial reads: an unknown `ui://` URI is a typed
//! refusal, a URI-less read is refused at the era guard, and a
//! gate detail carrying markup cannot break out of the
//! dashboard's embedded JSON block.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use slipway::app;

/// A self-provisioned scratch tree for one test: a generated
/// slipway config, the project roots it names, and one persisted
/// certification record (a `slipway_certify` result) whose gate
/// detail carries markup. Removed on drop.
struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "slipway-apps-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let light_show = dir.join("light-show");
        std::fs::create_dir_all(&light_show).expect("mkdir light-show root");
        let body = format!(
            "state_dir = \"{state}\"\n\
             forbidden_roots = []\n\
             signer_pubkeys = []\n\
             \n\
             [[projects]]\n\
             id = \"light-show\"\n\
             name = \"Light Show\"\n\
             package = \"ai.qompass.lightshow\"\n\
             root_dir = \"{light_show}\"\n\
             artifacts = []\n",
            state = dir.join("state").display(),
            light_show = light_show.display(),
        );
        std::fs::write(dir.join("config.toml"), body).expect("write generated config");
        // The persisted certification record the dashboard renders.
        let certs = dir.join("state").join("certifications");
        std::fs::create_dir_all(&certs).expect("mkdir certifications");
        let record = json!({
            "schema": "slipway.certification/v1",
            "project": "light-show",
            "channel": "google-play",
            "issued": "2026-12-09T00:00:00Z",
            "artifact": {"path": "app.aab", "sha256": "abc123", "size": 42,
                         "signature_state": "unsigned"},
            "gates": [
                {"gate": "signature_state", "result": "pass",
                 "detail": "measured signed", "evidence": {}},
                {"gate": "listing_images", "result": "fail",
                 "detail": "</script><script>alert(1)</script>", "evidence": {}},
            ],
            "verdict": "not_certified",
            "blocking": [{"gate": "listing_images", "result": "fail",
                          "detail": "</script><script>alert(1)</script>"}],
        });
        std::fs::write(
            certs.join("light-show-google-play-20261209T000000.json"),
            serde_json::to_string_pretty(&record).unwrap(),
        )
        .expect("write certification record");
        Scratch { dir }
    }

    fn config(&self) -> PathBuf {
        self.dir.join("config.toml")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

struct Session {
    child: Child,
    stdin: ChildStdin,
    reader: BufReader<std::process::ChildStdout>,
    next_id: i64,
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Session {
    fn spawn(scratch: &Scratch) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_slipway"))
            .arg("--config")
            .arg(scratch.config())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn slipway");
        let stdin = child.stdin.take().expect("stdin");
        let stdout = child.stdout.take().expect("stdout");
        Session {
            child,
            stdin,
            reader: BufReader::new(stdout),
            next_id: 0,
        }
    }

    fn send(&mut self, frame: &Value) {
        let mut line = serde_json::to_string(frame).unwrap();
        line.push('\n');
        self.stdin.write_all(line.as_bytes()).unwrap();
        self.stdin.flush().unwrap();
    }

    fn await_id(&mut self, id: i64) -> Value {
        let deadline = Instant::now() + Duration::from_secs(60);
        loop {
            assert!(Instant::now() < deadline, "timed out awaiting id {id}");
            let mut line = String::new();
            let n = self.reader.read_line(&mut line).expect("read frame");
            assert!(n > 0, "server closed the wire awaiting id {id}");
            let frame: Value = serde_json::from_str(&line)
                .unwrap_or_else(|_| panic!("non-JSON frame from server: {line}"));
            if frame["id"] == json!(id) {
                return frame;
            }
        }
    }

    fn rpc(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        self.send(&json!({
            "jsonrpc": "2.0", "id": id, "method": method, "params": params,
        }));
        self.await_id(id)
    }

    fn discover(&mut self, client_capabilities: Value) -> Value {
        let frame = self.rpc(
            "server/discover",
            json!({"_meta": meta(client_capabilities)}),
        );
        assert!(frame.get("result").is_some(), "discover failed: {frame}");
        frame["result"].clone()
    }

    /// The raw text result of `slipway_status` — compared
    /// byte-for-byte across sessions.
    fn call_status(&mut self, client_capabilities: &Value) -> String {
        let frame = self.rpc(
            "tools/call",
            json!({
                "name": "slipway_status",
                "arguments": {},
                "_meta": meta(client_capabilities.clone()),
            }),
        );
        let result = frame
            .get("result")
            .unwrap_or_else(|| panic!("no result: {frame}"));
        assert_ne!(
            result.get("isError").and_then(Value::as_bool),
            Some(true),
            "slipway_status errored: {frame}"
        );
        result["content"][0]["text"]
            .as_str()
            .expect("text content")
            .to_string()
    }
}

fn meta(client_capabilities: Value) -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientInfo": {"name": "slipway-apps-test", "version": "0.1.0"},
        "io.modelcontextprotocol/clientCapabilities": client_capabilities,
    })
}

fn ui_caps() -> Value {
    json!({"io.modelcontextprotocol/ui": {"mimeTypes": ["text/html;profile=mcp-app"]}})
}

#[test]
fn apps_session_negotiates_fetches_and_falls_back() {
    // Session A — the client declares the Apps extension.
    let scratch = Scratch::new();
    let mut a = Session::spawn(&scratch);
    let discovered = a.discover(ui_caps());
    let extensions = &discovered["capabilities"]["extensions"];
    assert_eq!(
        extensions["io.modelcontextprotocol/ui"]["mimeTypes"],
        json!(["text/html;profile=mcp-app"]),
        "discover advertises the Apps extension: {discovered}"
    );
    assert!(
        discovered["capabilities"]["tools"].is_object(),
        "tools capability kept: {discovered}"
    );
    assert!(
        discovered["capabilities"]["resources"].is_object(),
        "resources capability advertised: {discovered}"
    );

    let frame = a.rpc("resources/list", json!({"_meta": meta(ui_caps())}));
    let resources = frame["result"]["resources"]
        .as_array()
        .expect("resources array");
    assert_eq!(resources.len(), 1, "exactly the dashboard resource");
    let resource = &resources[0];
    assert_eq!(resource["uri"], app::DASHBOARD_URI);
    assert_eq!(resource["mimeType"], app::APP_MIME_TYPE);
    let csp = &resource["_meta"]["ui"]["csp"];
    for domain in [
        "connectDomains",
        "resourceDomains",
        "frameDomains",
        "baseUriDomains",
    ] {
        assert_eq!(csp[domain], json!([]), "CSP {domain} must be empty");
    }
    assert_eq!(resource["_meta"]["ui"]["permissions"], json!({}));

    let frame = a.rpc(
        "resources/read",
        json!({"uri": app::DASHBOARD_URI, "_meta": meta(ui_caps())}),
    );
    let contents = frame["result"]["contents"]
        .as_array()
        .expect("contents array");
    assert_eq!(contents.len(), 1);
    assert_eq!(contents[0]["mimeType"], app::APP_MIME_TYPE);
    let html = contents[0]["text"].as_str().expect("html text");
    assert!(
        html.contains("\"project\":\"light-show\""),
        "dashboard renders the fixture certification record: {html}"
    );
    assert!(
        html.contains("\"gate\":\"listing_images\""),
        "per-gate results are in the payload: {html}"
    );
    assert!(
        html.contains("id=\"dashboard-data\""),
        "payload block present"
    );
    // The hostile gate detail cannot close the embedded block:
    // the only literal closing tags are the template's own two.
    assert_eq!(
        html.matches("</script>").count(),
        2,
        "markup payload broke out of the embedded block: {html}"
    );
    assert!(html.contains("\\u003c/script>"));

    let frame = a.rpc("tools/list", json!({"_meta": meta(ui_caps())}));
    let tools = frame["result"]["tools"].as_array().expect("tools array");
    let status_tool = tools
        .iter()
        .find(|t| t["name"] == "slipway_status")
        .expect("slipway_status served");
    assert_eq!(
        status_tool["_meta"]["ui"]["resourceUri"],
        app::DASHBOARD_URI,
        "the backing tool's definition links its App resource"
    );

    let status_a = a.call_status(&ui_caps());
    let parsed: Value = serde_json::from_str(&status_a).expect("status text is JSON");
    assert_eq!(parsed["projects"][0]["id"], "light-show");
    drop(a);

    // Session B — the client withholds the extension entirely.
    // Same fixture tree as session A: the only variable is the
    // client's declared capabilities.
    let mut b = Session::spawn(&scratch);
    b.discover(json!({}));
    let status_b = b.call_status(&json!({}));
    assert_eq!(
        status_a, status_b,
        "slipway_status text must be byte-identical with and without the extension"
    );
    drop(b);
}

#[test]
fn unknown_resource_read_is_a_typed_refusal() {
    let scratch = Scratch::new();
    let mut s = Session::spawn(&scratch);
    s.discover(json!({}));
    let frame = s.rpc(
        "resources/read",
        json!({"uri": "ui://slipway/nope", "_meta": meta(json!({}))}),
    );
    let error = frame.get("error").expect("error frame");
    assert_eq!(error["code"], -32602, "invalid params: {frame}");
    assert!(
        error["message"]
            .as_str()
            .unwrap_or("")
            .contains("ui://slipway/nope"),
        "message names the requested URI: {frame}"
    );
    drop(s);
}

#[test]
fn read_without_uri_is_refused_at_the_guard() {
    let scratch = Scratch::new();
    let mut s = Session::spawn(&scratch);
    s.discover(json!({}));
    let frame = s.rpc("resources/read", json!({"_meta": meta(json!({}))}));
    let error = frame.get("error").expect("error frame");
    assert_eq!(error["code"], -32602, "guard params error: {frame}");
    assert_eq!(error["message"], "resources/read requires a uri");
    drop(s);
}
