//! The MCP Tasks extension surface (SEP-2663,
//! `io.modelcontextprotocol/tasks`): slipway's one
//! minutes-class execute verb, `slipway_build`, as a task.
//!
//! The shape, in plain words: a client that declares the
//! extension in a request's `_meta` client capabilities may
//! call `slipway_build` and get back a `CreateTaskResult` —
//! a task handle — instead of blocking on a release build
//! that may run for tens of minutes. The run itself is the
//! ordinary tool dispatch, executed on a worker thread; the
//! client polls `tasks/get` for status (with a live
//! `status_message` progress line), and the terminal state
//! carries the run's real result — the same `CallToolResult`
//! the synchronous call would have returned, `isError`
//! envelope included. Clients that do not declare the
//! extension never see any of this: their calls keep the
//! synchronous behaviour, byte for byte.
//!
//! Why only `slipway_build`: the candidacy rule (MCP Tasks
//! candidacy, 2026-12-19) converts per-tool, starting with
//! the single longest execute verb — never a blanket
//! surface. `slipway_build` runs under a 2 400 s deadline;
//! every other execute verb in this server is bounded at
//! 300 s or below and stays synchronous until its own
//! recorded comparison says otherwise.
//!
//! Cancellation — slipway's one genuine divergence from the
//! fleet's first Tasks surface (fathom): fathom's handlers
//! are single blocking calls with no mid-run checkpoint, so
//! its cancel is pre-dispatch only. Slipway's work is
//! subprocess execution, and the bounded runner
//! (`crate::exec`) already polls its child every 50 ms — a
//! real checkpoint. Each task record therefore carries a
//! cancel flag the build's runner observes: `tasks/cancel`
//! on a running build kills the child, the build writes its
//! `result: "cancelled"` receipt (receipts are memory; a
//! cancelled run is receipted too), and the task lands
//! `cancelled`. A cancel that arrives after the runner's
//! final checkpoint does not rewrite a landed outcome —
//! cooperative semantics, as on fathom's and phlow's
//! surfaces.
//!
//! No approval hold and no `input_required`: slipway's
//! authorization layer is its config and the Owner-signed
//! manifest gate on `slipway_sign`; builds hold for nobody.
//! `tasks/update` is implemented but has nothing to answer:
//! it refuses with the task's actual state.
//!
//! Refusal parity: the preflight refusals the synchronous
//! dispatch produces for a build call (unknown project, no
//! build command configured) are produced before a task is
//! created, synchronously, shaped exactly as the sync path
//! shapes them — a task is only created for a call that
//! would execute.
//!
//! Bounds (Tiger Style): the store holds at most
//! [`TASKS_MAX`] records and refuses new tasks when full
//! rather than evicting; terminal records are swept once
//! their TTL elapses; a task may sit in `working` for at
//! most [`TASK_WORKING_DEADLINE_MS`] — sized above the
//! build deadline — past which the run is presumed wedged
//! and the record is failed with a typed outcome-unknown
//! error the next time the store touches it.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rmcp::model::{DetailedTask, JsonObject, Task, TaskPayload, TaskStatus};
use serde_json::{Map, Value};

/// The task-capable tools: the candidacy's single longest
/// execute verb (see the module docs for the rule).
/// Membership is by exact tool name, decided here and
/// nowhere else.
pub const TASK_CAPABLE_TOOLS: &[&str] = &["slipway_build"];

/// Whether a tool name is in the task-capable set.
pub fn is_task_capable(name: &str) -> bool {
    TASK_CAPABLE_TOOLS.binary_search(&name).is_ok()
}

/// Most task records one store holds. A full store refuses
/// new tasks; it never evicts a record a client may still
/// poll. (Mirrors the fathom task store's bound.)
pub const TASKS_MAX: usize = 1024;

/// Advertised task TTL: a terminal record is retained at
/// least this long after creation and may be discarded
/// afterwards.
pub const TASK_TTL_MS: u64 = 3_600_000;

/// Suggested polling interval advertised on every task.
pub const TASK_POLL_INTERVAL_MS: u64 = 250;

/// Longest a task may remain in `working` before the store
/// presumes its run wedged and fails it (see
/// [`WORKING_DEADLINE_MESSAGE`]). Sized above the build
/// deadline (`exec::BUILD_TIMEOUT_SECS` = 2 400 s): a build
/// that obeys its own bound always lands first.
pub const TASK_WORKING_DEADLINE_MS: u64 = 3_600_000;

/// Typed failure carried by a task failed for exceeding its
/// working deadline: the run never landed an outcome, so
/// the honest terminal state is failure with the outcome
/// unknown (the fleet's async-tool discipline wording,
/// shared with fathom's and phlow's Tasks surfaces).
pub const WORKING_DEADLINE_MESSAGE: &str = "task working deadline exceeded: \
    the run did not reach a terminal state within its working \
    deadline; its outcome is unknown";

/// JSON-RPC internal error, the code the working-deadline
/// failure object carries.
const INTERNAL_ERROR: i32 = -32603;

/// Source of fallback nonce material for task ids when the
/// OS randomness source is unavailable (see
/// [`mint_task_id`]).
static FALLBACK_NONCE: AtomicU64 = AtomicU64::new(0);

/// Mint an unguessable task id: `task-` plus 128 bits of
/// randomness as hex. SEP-2663 (Final) requires task ids to
/// be unguessable — there is no `tasks/list` precisely
/// because ids cannot be enumerated — so an id must never
/// be a sequence a client could predict or walk. (The
/// fleet's enumerable-id defect and its cure are recorded
/// in fathom's tasks module, 2026-12-12; this helper is the
/// same cure.) The `task-` prefix is kept so broker and
/// server logs stay greppable; it carries no information.
fn mint_task_id() -> String {
    let mut bytes = [0u8; 16];
    let filled = std::fs::File::open("/dev/urandom")
        .and_then(|mut f| {
            use std::io::Read;
            f.read_exact(&mut bytes)
        })
        .is_ok();
    if !filled {
        // Fallback: SplitMix64 over time, pid, and a nonce —
        // never sequential, never the counter itself.
        let mut state = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0)
            ^ (u64::from(std::process::id()) << 32)
            ^ FALLBACK_NONCE
                .fetch_add(1, Ordering::Relaxed)
                .wrapping_mul(0x9E37_79B9_7F4A_7C15);
        for byte in &mut bytes {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            *byte = (z ^ (z >> 31)) as u8;
        }
    }
    let mut id = String::with_capacity(37);
    id.push_str("task-");
    for byte in bytes {
        id.push_str(&format!("{byte:02x}"));
    }
    id
}

/// One task record. The wire state is rebuilt from the
/// record on every read ([`TaskStore::snapshot`]), so the
/// record is the single source of truth.
struct TaskRecord {
    /// Current status payload (its `status()` is the task status).
    payload: TaskPayload,
    /// ISO 8601 creation timestamp (wire).
    created_at: String,
    /// ISO 8601 last-transition timestamp (wire).
    last_updated_at: String,
    /// When the record reached a terminal state (TTL sweeping).
    terminal_at: Option<Instant>,
    /// A cooperative cancel arrived while the task was working.
    cancel_requested: bool,
    /// The flag the build's runner polls (see the module
    /// docs): `tasks/cancel` sets it, the runner kills its
    /// child at the next checkpoint.
    cancel_flag: Arc<AtomicBool>,
    /// Latest progress line from the worker, surfaced as
    /// the wire `statusMessage` while the task runs.
    progress: Option<String>,
    /// When the record entered `working`; `None` in every
    /// other state. The working deadline is measured from here.
    working_since: Option<Instant>,
}

impl TaskRecord {
    /// The wire `Task` metadata for the current state.
    fn wire_task(&self, id: &str) -> Task {
        let task = Task::new(
            id.to_owned(),
            self.payload.status(),
            self.created_at.clone(),
            self.last_updated_at.clone(),
        )
        .with_ttl_ms(TASK_TTL_MS)
        .with_poll_interval_ms(TASK_POLL_INTERVAL_MS);
        match &self.progress {
            Some(message) => task.with_status_message(message.clone()),
            None => task,
        }
    }

    /// Note a state transition: refresh the wire timestamp
    /// and, on reaching a terminal state, start the TTL
    /// clock.
    fn transition(&mut self) {
        self.last_updated_at = crate::exec::now_rfc3339();
        if self.payload.status().is_terminal() && self.terminal_at.is_none() {
            self.terminal_at = Some(Instant::now());
        }
        // The working clock runs exactly while the record is
        // in `working`: entering the state (re)starts it,
        // leaving the state clears it. (The mutations that
        // stay in `working` — recording a cancel request,
        // setting progress — do not call `transition`, so the
        // clock keeps its start.)
        self.working_since = if matches!(self.payload, TaskPayload::Working) {
            Some(Instant::now())
        } else {
            None
        };
    }

    /// Whether the record has sat in `working` past its
    /// deadline and its run must be presumed wedged.
    fn working_overdue(&self, now: Instant) -> bool {
        match self.working_since {
            Some(since) => {
                matches!(self.payload, TaskPayload::Working)
                    && now.duration_since(since) >= Duration::from_millis(TASK_WORKING_DEADLINE_MS)
            }
            None => false,
        }
    }

    /// Fail the record if it is past its working deadline;
    /// returns whether it transitioned. A worker that lands
    /// its outcome afterwards still records it through
    /// [`TaskStore::finish`] — the same posture as a
    /// mid-execution cancel, where the landed outcome
    /// stands.
    fn apply_working_deadline(&mut self, now: Instant) -> bool {
        if !self.working_overdue(now) {
            return false;
        }
        self.payload = TaskPayload::Failed {
            error: error_object(INTERNAL_ERROR, WORKING_DEADLINE_MESSAGE),
        };
        self.transition();
        true
    }

    /// Whether the record is a terminal record past its TTL
    /// and may be discarded.
    fn expired(&self, now: Instant) -> bool {
        match self.terminal_at {
            Some(terminal) => now.duration_since(terminal) >= Duration::from_millis(TASK_TTL_MS),
            None => false,
        }
    }
}

/// The task store: bounded, TTL-swept, behind one mutex.
/// All state transitions happen here; the handler owns only
/// the worker threads that execute released calls.
pub struct TaskStore {
    inner: Mutex<StoreInner>,
}

struct StoreInner {
    records: BTreeMap<String, TaskRecord>,
}

impl TaskStore {
    /// A new, empty store.
    pub fn new() -> TaskStore {
        TaskStore {
            inner: Mutex::new(StoreInner {
                records: BTreeMap::new(),
            }),
        }
    }

    /// Create a task record in `working` and return its wire
    /// seed state; the caller spawns its worker with its own
    /// copy of the call.
    ///
    /// Fails with [`TaskStoreFull`] when the store is at
    /// bound after sweeping expired records.
    pub fn create(&self) -> Result<Task, TaskStoreFull> {
        let mut inner = self.inner.lock().expect("task store lock");
        sweep_expired(&mut inner);
        fail_overdue_working(&mut inner);
        if inner.records.len() >= TASKS_MAX {
            return Err(TaskStoreFull);
        }
        // Unguessable id (see `mint_task_id`); re-mint on the
        // astronomically unlikely collision with a live
        // record.
        let id = loop {
            let candidate = mint_task_id();
            if !inner.records.contains_key(&candidate) {
                break candidate;
            }
        };
        let now = crate::exec::now_rfc3339();
        let record = TaskRecord {
            payload: TaskPayload::Working,
            created_at: now.clone(),
            last_updated_at: now,
            terminal_at: None,
            cancel_requested: false,
            cancel_flag: Arc::new(AtomicBool::new(false)),
            progress: None,
            working_since: Some(Instant::now()),
        };
        let task = record.wire_task(&id);
        inner.records.insert(id, record);
        Ok(task)
    }

    /// The current wire state of one task, or `None` if the
    /// id is unknown (including swept past its TTL).
    pub fn snapshot(&self, id: &str) -> Option<DetailedTask> {
        let mut inner = self.inner.lock().expect("task store lock");
        fail_overdue_working(&mut inner);
        if let Some(record) = inner.records.get(id)
            && record.expired(Instant::now())
        {
            inner.records.remove(id);
            return None;
        }
        inner
            .records
            .get(id)
            .map(|record| DetailedTask::new(record.wire_task(id), record.payload.clone()))
    }

    /// The cancel flag a worker hands to the build's runner
    /// for this task (see the module docs). `None` for an
    /// unknown id.
    pub fn cancel_flag(&self, id: &str) -> Option<Arc<AtomicBool>> {
        let inner = self.inner.lock().expect("task store lock");
        inner.records.get(id).map(|r| Arc::clone(&r.cancel_flag))
    }

    /// Record the worker's latest progress line; surfaced
    /// as the wire `statusMessage` on the next snapshot. A
    /// no-op for unknown or terminal records — progress from
    /// a finished run must not resurrect its line.
    pub fn set_progress(&self, id: &str, message: String) {
        let mut inner = self.inner.lock().expect("task store lock");
        if let Some(record) = inner.records.get_mut(id)
            && matches!(record.payload, TaskPayload::Working)
        {
            record.progress = Some(message);
        }
    }

    /// `tasks/update` has nothing to answer on this server:
    /// no slipway task is ever created awaiting input (see
    /// the module docs). The refusal names the task's actual
    /// state; an unknown id refuses as unknown.
    pub fn update(&self, id: &str) -> Result<(), String> {
        let mut inner = self.inner.lock().expect("task store lock");
        fail_overdue_working(&mut inner);
        let Some(record) = inner.records.get(id) else {
            return Err(format!("unknown task: {id}"));
        };
        Err(format!(
            "task {id} is not awaiting input (status: {})",
            status_name(record.payload.status())
        ))
    }

    /// Cooperative cancellation. A working task records the
    /// request AND trips its cancel flag: a build already
    /// running observes the flag at its runner's next
    /// checkpoint (50 ms cadence) and is killed; a build not
    /// yet dispatched is stopped by
    /// [`TaskStore::begin_execution`]. A terminal task is a
    /// no-op acknowledgement.
    pub fn cancel(&self, id: &str) -> Result<(), String> {
        let mut inner = self.inner.lock().expect("task store lock");
        fail_overdue_working(&mut inner);
        let Some(record) = inner.records.get_mut(id) else {
            return Err(format!("unknown task: {id}"));
        };
        if matches!(record.payload, TaskPayload::Working) {
            record.cancel_requested = true;
            record.cancel_flag.store(true, Ordering::SeqCst);
        }
        Ok(())
    }

    /// A worker's pre-dispatch check: `false` means the task
    /// was cancelled while queued and must not execute (the
    /// record is already terminal `cancelled`).
    pub fn begin_execution(&self, id: &str) -> bool {
        let mut inner = self.inner.lock().expect("task store lock");
        let Some(record) = inner.records.get_mut(id) else {
            return false;
        };
        if record.apply_working_deadline(Instant::now()) {
            return false;
        }
        if record.cancel_requested && matches!(record.payload, TaskPayload::Working) {
            record.payload = TaskPayload::Cancelled;
            record.transition();
            return false;
        }
        true
    }

    /// Land a finished worker's outcome as the task's
    /// terminal state. A cancel that arrived after the
    /// runner's final checkpoint does not rewrite the
    /// outcome (cooperative cancellation); a run the runner
    /// itself killed lands `cancelled` through here, from
    /// the worker.
    pub fn finish(&self, id: &str, payload: TaskPayload) {
        let mut inner = self.inner.lock().expect("task store lock");
        if let Some(record) = inner.records.get_mut(id) {
            record.payload = payload;
            record.transition();
        }
    }
}

impl Default for TaskStore {
    fn default() -> TaskStore {
        TaskStore::new()
    }
}

/// The store is at its record bound; the task was not created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskStoreFull;

/// Drop terminal records past their TTL.
fn sweep_expired(inner: &mut StoreInner) {
    let now = Instant::now();
    inner.records.retain(|_, record| !record.expired(now));
}

/// Fail every record past its working deadline (see
/// [`TaskRecord::apply_working_deadline`]). Applied lazily
/// at the store's entry points: the store has no timer
/// thread, so a wedged task transitions the next time any
/// call touches the store — and a polling client therefore
/// always observes the terminal truth rather than `working`
/// forever.
fn fail_overdue_working(inner: &mut StoreInner) {
    let now = Instant::now();
    for record in inner.records.values_mut() {
        record.apply_working_deadline(now);
    }
}

/// The wire name of a task status (the extension's snake_case).
fn status_name(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::Working => "working",
        TaskStatus::InputRequired => "input_required",
        TaskStatus::Completed => "completed",
        TaskStatus::Failed => "failed",
        TaskStatus::Cancelled => "cancelled",
        _ => "unknown",
    }
}

/// Build a JSON-RPC error object (the `failed` payload's
/// error shape).
pub fn error_object(code: i32, message: &str) -> JsonObject {
    let mut error = Map::new();
    error.insert("code".to_owned(), Value::from(code));
    error.insert("message".to_owned(), Value::String(message.to_owned()));
    error
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- validation half ----

    #[test]
    fn lifecycle_completes_with_result() {
        let store = TaskStore::new();
        let task = store.create().unwrap();
        let id = task.task_id.clone();
        assert!(id.starts_with("task-") && id.len() == 37);
        let snap = store.snapshot(&id).unwrap();
        assert_eq!(snap.task.status, TaskStatus::Working);
        assert_eq!(snap.task.ttl_ms, Some(TASK_TTL_MS));
        assert_eq!(snap.task.poll_interval_ms, Some(TASK_POLL_INTERVAL_MS));
        assert!(store.begin_execution(&id));
        store.finish(&id, TaskPayload::Completed { result: Map::new() });
        let snap = store.snapshot(&id).unwrap();
        assert_eq!(snap.task.status, TaskStatus::Completed);
    }

    #[test]
    fn ids_are_unguessable_and_distinct() {
        let store = TaskStore::new();
        let a = store.create().unwrap().task_id;
        let b = store.create().unwrap().task_id;
        assert_ne!(a, b);
        // Not a walkable sequence: the suffix is 128 bits of
        // randomness as hex, never a counter.
        assert_eq!(a.len(), 37);
        assert!(a[5..].chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn progress_line_rides_the_snapshot() {
        let store = TaskStore::new();
        let id = store.create().unwrap().task_id;
        assert_eq!(store.snapshot(&id).unwrap().task.status_message, None);
        store.set_progress(&id, "build light-show: 42s elapsed".to_string());
        assert_eq!(
            store.snapshot(&id).unwrap().task.status_message.as_deref(),
            Some("build light-show: 42s elapsed")
        );
        // Progress from a finished run must not land.
        store.finish(&id, TaskPayload::Cancelled);
        store.set_progress(&id, "late".to_string());
        assert_eq!(
            store.snapshot(&id).unwrap().task.status_message.as_deref(),
            Some("build light-show: 42s elapsed")
        );
    }

    // ---- adversarial half ----

    #[test]
    fn cancel_before_dispatch_lands_cancelled() {
        let store = TaskStore::new();
        let id = store.create().unwrap().task_id;
        store.cancel(&id).unwrap();
        assert!(!store.begin_execution(&id));
        assert_eq!(
            store.snapshot(&id).unwrap().task.status,
            TaskStatus::Cancelled
        );
    }

    #[test]
    fn cancel_trips_the_runner_flag() {
        let store = TaskStore::new();
        let id = store.create().unwrap().task_id;
        let flag = store.cancel_flag(&id).unwrap();
        assert!(!flag.load(Ordering::SeqCst));
        store.cancel(&id).unwrap();
        assert!(flag.load(Ordering::SeqCst));
    }

    #[test]
    fn cancel_on_terminal_task_is_a_noop() {
        let store = TaskStore::new();
        let id = store.create().unwrap().task_id;
        store.finish(&id, TaskPayload::Completed { result: Map::new() });
        store.cancel(&id).unwrap();
        assert_eq!(
            store.snapshot(&id).unwrap().task.status,
            TaskStatus::Completed
        );
    }

    #[test]
    fn unknown_task_refusals() {
        let store = TaskStore::new();
        assert!(store.snapshot("task-nope").is_none());
        assert!(store.cancel("task-nope").is_err());
        assert!(store.update("task-nope").is_err());
        assert!(store.cancel_flag("task-nope").is_none());
        assert!(!store.begin_execution("task-nope"));
    }

    #[test]
    fn update_refuses_naming_the_state() {
        let store = TaskStore::new();
        let id = store.create().unwrap().task_id;
        let err = store.update(&id).unwrap_err();
        assert!(err.contains("not awaiting input"));
        assert!(err.contains("working"));
    }

    #[test]
    fn expired_terminal_record_is_swept() {
        let store = TaskStore::new();
        let id = store.create().unwrap().task_id;
        store.finish(&id, TaskPayload::Cancelled);
        {
            let mut inner = store.inner.lock().unwrap();
            let record = inner.records.get_mut(&id).unwrap();
            record.terminal_at = Some(Instant::now() - Duration::from_millis(TASK_TTL_MS + 1_000));
        }
        assert!(store.snapshot(&id).is_none());
    }
}
