//! Axum HTTP API for Suparagent.

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use suparagent_core::{Agent, Approval, ApprovalMode, ApprovalStatus, Id, MemoryEntry, Routine, RoutineStatus, Task, TaskStatus, Thread, TurnRole};
use suparagent_store::Store;

#[derive(Clone)]
pub struct AppState {
    pub store: Store,
}

#[derive(Debug, Deserialize)]
struct OwnerQuery { owner_id: Option<String> }

#[derive(Debug, Deserialize)]
struct MemoryQuery { owner_id: Option<String>, agent_id: Option<String> }

impl From<MemoryQuery> for OwnerQuery { fn from(m: MemoryQuery) -> Self { OwnerQuery { owner_id: m.owner_id } } }

fn owner_mem(q: &MemoryQuery, headers: &HeaderMap) -> String {
    q.owner_id.clone()
        .or_else(|| headers.get("x-owner-id").and_then(|v| v.to_str().ok()).map(String::from))
        .unwrap_or_else(|| "default".into())
}

fn owner(q: &OwnerQuery, headers: &HeaderMap) -> String {
    q.owner_id
        .clone()
        .or_else(|| headers.get("x-owner-id").and_then(|v| v.to_str().ok()).map(String::from))
        .unwrap_or_else(|| "default".into())
}

fn err(status: StatusCode, msg: &str) -> Response {
    (status, Json(json!({"error": msg}))).into_response()
}

fn map_err(e: suparagent_core::DomainError) -> Response {
    use suparagent_core::DomainError::*;
    match e {
        NotFound(_) => err(StatusCode::NOT_FOUND, &e.to_string()),
        DuplicateName(_) => err(StatusCode::CONFLICT, &e.to_string()),
        InvalidState(_) => err(StatusCode::BAD_REQUEST, &e.to_string()),
    }
}

// --- DTOs ---
#[derive(Deserialize)]
struct CreateAgentReq {
    name: String,
    workspace: String,
    role: Option<String>,
    description: Option<String>,
    instructions: Option<String>,
    engine: Option<String>,
    model: Option<String>,
    approval_mode: Option<ApprovalMode>,
}

#[derive(Deserialize)]
struct CreateThreadReq { title: String }

#[derive(Deserialize)]
struct AddTurnReq { role: TurnRole, content: String }

#[derive(Deserialize)]
struct CreateApprovalReq { action_summary: String, thread_id: Option<Id> }

#[derive(Deserialize)]
struct ResolveReq { status: ApprovalStatus }

#[derive(Deserialize)]
struct CreateRoutineReq { name: String, schedule: String, prompt: String }

#[derive(Deserialize)]
struct CreateMemoryReq { kind: String, content: String, agent_id: Option<Id> }

#[derive(Deserialize)]
struct CreateTaskReq { title: String, description: Option<String>, agent_id: Option<Id> }

#[derive(Deserialize)]
struct SetStatusReq { status: String }
// --- handlers ---
async fn health() -> Json<serde_json::Value> {
    Json(json!({"status": "ok", "service": "suparagent-rust"}))
}

async fn create_agent(State(s): State<AppState>, headers: HeaderMap, Query(q): Query<OwnerQuery>, Json(body): Json<CreateAgentReq>) -> Response {
    let mut a = Agent::new(owner(&q, &headers), body.name, body.workspace);
    if let Some(r) = body.role { a.role = r; }
    if let Some(d) = body.description { a.description = d; }
    if let Some(i) = body.instructions { a.instructions = i; }
    if let Some(e) = body.engine { a.engine = e; }
    if let Some(m) = body.model { a.model = Some(m); }
    if let Some(m) = body.approval_mode { a.approval_mode = m; }
    match s.store.create_agent(a) {
        Ok(a) => (StatusCode::CREATED, Json(serde_json::to_value(a).unwrap())).into_response(),
        Err(e) => map_err(e),
    }
}

async fn list_agents(State(s): State<AppState>, headers: HeaderMap, Query(q): Query<OwnerQuery>) -> Json<serde_json::Value> {
    let agents = s.store.list_agents(&owner(&q, &headers));
    Json(serde_json::to_value(agents).unwrap())
}

async fn archive_agent(State(s): State<AppState>, Path(id): Path<Id>) -> Response {
    match s.store.archive_agent(id) {
        Ok(a) => Json(serde_json::to_value(a).unwrap()).into_response(),
        Err(e) => map_err(e),
    }
}

async fn create_thread(State(s): State<AppState>, Path(agent_id): Path<Id>, headers: HeaderMap, Query(q): Query<OwnerQuery>, Json(body): Json<CreateThreadReq>) -> Response {
    let t = Thread::new(agent_id, owner(&q, &headers), body.title);
    match s.store.create_thread(t) {
        Ok(t) => (StatusCode::CREATED, Json(serde_json::to_value(t).unwrap())).into_response(),
        Err(e) => map_err(e),
    }
}

async fn add_turn(State(s): State<AppState>, Path(thread_id): Path<Id>, Json(body): Json<AddTurnReq>) -> Response {
    match s.store.add_turn(thread_id, body.role, body.content) {
        Ok(t) => Json(serde_json::to_value(t).unwrap()).into_response(),
        Err(e) => map_err(e),
    }
}

async fn turns(State(s): State<AppState>, Path(thread_id): Path<Id>) -> Json<serde_json::Value> {
    Json(serde_json::to_value(s.store.turns(thread_id)).unwrap())
}

async fn create_approval(State(s): State<AppState>, Path(agent_id): Path<Id>, Json(body): Json<CreateApprovalReq>) -> Response {
    let ap = Approval::new(agent_id, body.thread_id, body.action_summary);
    match s.store.create_approval(ap) {
        Ok(ap) => (StatusCode::CREATED, Json(serde_json::to_value(ap).unwrap())).into_response(),
        Err(e) => map_err(e),
    }
}

async fn resolve_approval(State(s): State<AppState>, Path(id): Path<Id>, Json(body): Json<ResolveReq>) -> Response {
    match s.store.resolve_approval(id, body.status) {
        Ok(ap) => Json(serde_json::to_value(ap).unwrap()).into_response(),
        Err(e) => map_err(e),
    }
}

async fn create_routine(State(s): State<AppState>, Path(agent_id): Path<Id>, headers: HeaderMap, Query(q): Query<OwnerQuery>, Json(body): Json<CreateRoutineReq>) -> Response {
    let r = Routine::new(owner(&q, &headers), agent_id, body.name, body.schedule, body.prompt);
    match s.store.create_routine(r) {
        Ok(r) => (StatusCode::CREATED, Json(serde_json::to_value(r).unwrap())).into_response(),
        Err(e) => map_err(e),
    }
}

async fn list_routines(State(s): State<AppState>, headers: HeaderMap, Query(q): Query<OwnerQuery>) -> Json<serde_json::Value> {
    Json(serde_json::to_value(s.store.list_routines(&owner(&q, &headers))).unwrap())
}

async fn toggle_routine(State(s): State<AppState>, Path(id): Path<Id>, Json(body): Json<SetStatusReq>) -> Response {
    let status = match body.status.as_str() {
        "enabled" => RoutineStatus::Enabled,
        "paused" => RoutineStatus::Paused,
        _ => return err(StatusCode::BAD_REQUEST, "unknown status"),
    };
    match s.store.set_routine_status(id, status) {
        Ok(r) => Json(serde_json::to_value(r).unwrap()).into_response(),
        Err(e) => map_err(e),
    }
}

async fn add_memory(State(s): State<AppState>, headers: HeaderMap, Query(q): Query<OwnerQuery>, Json(body): Json<CreateMemoryReq>) -> Response {
    let e = MemoryEntry::new(owner(&q, &headers), body.agent_id, body.kind, body.content);
    match s.store.add_memory(e) {
        Ok(e) => (StatusCode::CREATED, Json(serde_json::to_value(e).unwrap())).into_response(),
        Err(e) => map_err(e),
    }
}

async fn list_memory(State(s): State<AppState>, headers: HeaderMap, Query(q): Query<MemoryQuery>) -> Json<serde_json::Value> {
    let agent_id = q.agent_id.as_deref().and_then(|s| s.parse().ok());
    Json(serde_json::to_value(s.store.memories_for(&owner_mem(&q, &headers), agent_id)).unwrap())
}

async fn create_task(State(s): State<AppState>, headers: HeaderMap, Query(q): Query<OwnerQuery>, Json(body): Json<CreateTaskReq>) -> Response {
    let mut t = Task::new(owner(&q, &headers), body.title);
    t.description = body.description.unwrap_or_default();
    t.agent_id = body.agent_id;
    match s.store.create_task(t) {
        Ok(t) => (StatusCode::CREATED, Json(serde_json::to_value(t).unwrap())).into_response(),
        Err(e) => map_err(e),
    }
}

async fn list_tasks(State(s): State<AppState>, headers: HeaderMap, Query(q): Query<OwnerQuery>) -> Json<serde_json::Value> {
    Json(serde_json::to_value(s.store.list_tasks(&owner(&q, &headers))).unwrap())
}

async fn set_task_status(State(s): State<AppState>, Path(id): Path<Id>, Json(body): Json<SetStatusReq>) -> Response {
    let status = match body.status.as_str() {
        "todo" => TaskStatus::Todo,
        "in_progress" => TaskStatus::InProgress,
        "done" => TaskStatus::Done,
        "blocked" => TaskStatus::Blocked,
        _ => return err(StatusCode::BAD_REQUEST, "unknown status"),
    };
    match s.store.set_task_status(id, status) {
        Ok(t) => Json(serde_json::to_value(t).unwrap()).into_response(),
        Err(e) => map_err(e),
    }
}

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/healthz", get(health))
        .route("/agents", post(create_agent).get(list_agents))
        .route("/agents/{id}/archive", post(archive_agent))
        .route("/agents/{id}/threads", post(create_thread))
        .route("/threads/{id}/turns", post(add_turn).get(turns))
        .route("/agents/{id}/approvals", post(create_approval))
        .route("/approvals/{id}/resolve", post(resolve_approval))
        .route("/agents/{id}/routines", post(create_routine))
        .route("/routines", get(list_routines))
        .route("/routines/{id}", post(toggle_routine))
        .route("/memory", post(add_memory).get(list_memory))
        .route("/tasks", post(create_task).get(list_tasks))
        .route("/tasks/{id}", post(set_task_status))
        .with_state(state)
}

pub async fn serve(state: AppState, addr: std::net::SocketAddr) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app(state)).await
}

pub fn state_from_env() -> AppState {
    AppState { store: Store::new() }
}
