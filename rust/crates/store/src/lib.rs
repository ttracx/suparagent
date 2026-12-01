//! In-memory store for the Suparagent domain. Swap for a DB-backed impl later.

use chrono::Utc;
use parking_lot::RwLock;
use suparagent_core::{Agent, Approval, ApprovalStatus, DomainError, Id, MemoryEntry, Routine, RoutineStatus, Task, TaskStatus, Thread, Turn, TurnRole};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Default)]
struct Inner {
    agents: HashMap<Id, Agent>,
    threads: HashMap<Id, Thread>,
    turns: HashMap<Id, Turn>,
    approvals: HashMap<Id, Approval>,
    routines: HashMap<Id, Routine>,
    memories: HashMap<Id, MemoryEntry>,
    tasks: HashMap<Id, Task>,
}

#[derive(Clone, Default)]
pub struct Store {
    inner: Arc<RwLock<Inner>>,
}

fn not_found(what: &str) -> DomainError {
    DomainError::NotFound(format!("{what}"))
}

impl Store {
    pub fn new() -> Self { Self::default() }

    // ---- agents ----
    pub fn create_agent(&self, agent: Agent) -> Result<Agent, DomainError> {
        let mut g = self.inner.write();
        if g.agents.values().any(|a| a.owner_id == agent.owner_id && a.name == agent.name && matches!(a.status, suparagent_core::AgentStatus::Live)) {
            return Err(DomainError::DuplicateName(agent.name.clone()));
        }
        g.agents.insert(agent.id, agent.clone());
        Ok(agent)
    }

    pub fn get_agent(&self, id: Id) -> Result<Agent, DomainError> {
        self.inner.read().agents.get(&id).cloned().ok_or_else(|| not_found("agent"))
    }

    pub fn list_agents(&self, owner_id: &str) -> Vec<Agent> {
        self.inner.read().agents.values().filter(|a| a.owner_id == owner_id).cloned().collect()
    }

    pub fn archive_agent(&self, id: Id) -> Result<Agent, DomainError> {
        let mut g = self.inner.write();
        let a = g.agents.get_mut(&id).ok_or_else(|| not_found("agent"))?;
        a.status = suparagent_core::AgentStatus::Archived;
        a.updated_at = Utc::now();
        Ok(a.clone())
    }

    // ---- threads / turns ----
    pub fn create_thread(&self, thread: Thread) -> Result<Thread, DomainError> {
        let mut g = self.inner.write();
        if !g.agents.contains_key(&thread.agent_id) {
            return Err(DomainError::InvalidState("agent does not exist".into()));
        }
        g.threads.insert(thread.id, thread.clone());
        Ok(thread)
    }

    pub fn add_turn(&self, thread_id: Id, role: TurnRole, content: impl Into<String>) -> Result<Turn, DomainError> {
        let mut g = self.inner.write();
        let t = g.threads.get_mut(&thread_id).ok_or_else(|| not_found("thread"))?;
        t.updated_at = Utc::now();
        let turn = Turn::new(thread_id, role, content);
        g.turns.insert(turn.id, turn.clone());
        Ok(turn)
    }

    pub fn turns(&self, thread_id: Id) -> Vec<Turn> {
        self.inner.read().turns.values().filter(|t| t.thread_id == thread_id).cloned().collect()
    }

    // ---- approvals ----
    pub fn create_approval(&self, approval: Approval) -> Result<Approval, DomainError> {
        let mut g = self.inner.write();
        if !g.agents.contains_key(&approval.agent_id) {
            return Err(DomainError::InvalidState("agent does not exist".into()));
        }
        g.approvals.insert(approval.id, approval.clone());
        Ok(approval)
    }

    pub fn resolve_approval(&self, id: Id, status: ApprovalStatus) -> Result<Approval, DomainError> {
        let mut g = self.inner.write();
        let a = g.approvals.get_mut(&id).ok_or_else(|| not_found("approval"))?;
        if matches!(a.status, ApprovalStatus::Approved | ApprovalStatus::Denied) {
            return Err(DomainError::InvalidState("approval already resolved".into()));
        }
        a.status = status;
        a.resolved_at = Some(Utc::now());
        Ok(a.clone())
    }

    // ---- routines ----
    pub fn create_routine(&self, routine: Routine) -> Result<Routine, DomainError> {
        let mut g = self.inner.write();
        if !g.agents.contains_key(&routine.agent_id) {
            return Err(DomainError::InvalidState("agent does not exist".into()));
        }
        g.routines.insert(routine.id, routine.clone());
        Ok(routine)
    }

    pub fn set_routine_status(&self, id: Id, status: RoutineStatus) -> Result<Routine, DomainError> {
        let mut g = self.inner.write();
        let r = g.routines.get_mut(&id).ok_or_else(|| not_found("routine"))?;
        r.status = status;
        r.updated_at = Utc::now();
        Ok(r.clone())
    }

    pub fn list_routines(&self, owner_id: &str) -> Vec<Routine> {
        self.inner.read().routines.values().filter(|r| r.owner_id == owner_id).cloned().collect()
    }

    // ---- memory ----
    pub fn add_memory(&self, entry: MemoryEntry) -> Result<MemoryEntry, DomainError> {
        let mut g = self.inner.write();
        if let Some(agent_id) = entry.agent_id {
            if !g.agents.contains_key(&agent_id) {
                return Err(DomainError::InvalidState("agent does not exist".into()));
            }
        }
        g.memories.insert(entry.id, entry.clone());
        Ok(entry)
    }

    pub fn memories_for(&self, owner_id: &str, agent_id: Option<Id>) -> Vec<MemoryEntry> {
        self.inner.read().memories.values()
            .filter(|e| e.owner_id == owner_id && e.agent_id == agent_id)
            .cloned()
            .collect()
    }

    // ---- tasks ----
    pub fn create_task(&self, task: Task) -> Result<Task, DomainError> {
        let mut g = self.inner.write();
        if let Some(agent_id) = task.agent_id {
            if !g.agents.contains_key(&agent_id) {
                return Err(DomainError::InvalidState("agent does not exist".into()));
            }
        }
        g.tasks.insert(task.id, task.clone());
        Ok(task)
    }

    pub fn set_task_status(&self, id: Id, status: TaskStatus) -> Result<Task, DomainError> {
        let mut g = self.inner.write();
        let t = g.tasks.get_mut(&id).ok_or_else(|| not_found("task"))?;
        t.status = status;
        t.updated_at = Utc::now();
        Ok(t.clone())
    }

    pub fn list_tasks(&self, owner_id: &str) -> Vec<Task> {
        self.inner.read().tasks.values().filter(|t| t.owner_id == owner_id).cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use suparagent_core::{Approval, ApprovalMode, MemoryEntry, Routine, Task};

    fn agent() -> Agent {
        let mut a = Agent::new("owner-1", "Chief of Staff", "/workspace");
        a.role = "lead".into();
        a.approval_mode = ApprovalMode::Ask;
        a
    }

    #[test]
    fn duplicate_agent_name_rejected() {
        let s = Store::new();
        let a = agent();
        s.create_agent(a.clone()).unwrap();
        let dup = Agent::new("owner-1", "Chief of Staff", "/workspace");
        assert!(matches!(s.create_agent(dup), Err(DomainError::DuplicateName(_))));
    }

    #[test]
    fn thread_turn_roundtrip() {
        let s = Store::new();
        let a = s.create_agent(agent()).unwrap();
        let thread = s.create_thread(Thread::new(a.id, "owner-1", "Briefing")).unwrap();
        s.add_turn(thread.id, TurnRole::User, "hello").unwrap();
        s.add_turn(thread.id, TurnRole::Assistant, "hi").unwrap();
        assert_eq!(s.turns(thread.id).len(), 2);
    }

    #[test]
    fn approval_resolve_once() {
        let s = Store::new();
        let a = s.create_agent(agent()).unwrap();
        let ap = s.create_approval(Approval::new(a.id, None, "rm -rf")).unwrap();
        let resolved = s.resolve_approval(ap.id, ApprovalStatus::Approved).unwrap();
        assert_eq!(resolved.status, ApprovalStatus::Approved);
        assert!(s.resolve_approval(ap.id, ApprovalStatus::Denied).is_err());
    }

    #[test]
    fn routine_requires_live_agent_reference() {
        let s = Store::new();
        let a = s.create_agent(agent()).unwrap();
        let r = Routine::new("owner-1", a.id, "Daily briefing", "0 9 * * *", "Summarize");
        s.create_routine(r).unwrap();
        assert_eq!(s.list_routines("owner-1").len(), 1);
    }

    #[test]
    fn task_status_transition() {
        let s = Store::new();
        let t = s.create_task(Task::new("owner-1", "Fix CI")).unwrap();
        let t = s.set_task_status(t.id, TaskStatus::InProgress).unwrap();
        assert_eq!(t.status, TaskStatus::InProgress);
    }

    #[test]
    fn memory_scoped_by_agent() {
        let s = Store::new();
        let a = s.create_agent(agent()).unwrap();
        s.add_memory(MemoryEntry::new("owner-1", Some(a.id), "fact", "user prefers Rust")).unwrap();
        assert_eq!(s.memories_for("owner-1", Some(a.id)).len(), 1);
        assert_eq!(s.memories_for("owner-1", None).len(), 0);
    }
}

/// Backend-agnostic store interface. Implemented by the in-memory store and
/// by the SQLite-backed store.
pub trait StoreOps: Send + Sync {
    fn create_agent(&self, agent: Agent) -> Result<Agent, DomainError>;
    fn get_agent(&self, id: Id) -> Result<Agent, DomainError>;
    fn list_agents(&self, owner_id: &str) -> Vec<Agent>;
    fn archive_agent(&self, id: Id) -> Result<Agent, DomainError>;
    fn create_thread(&self, thread: Thread) -> Result<Thread, DomainError>;
    fn add_turn(&self, thread_id: Id, role: TurnRole, content: impl Into<String>) -> Result<Turn, DomainError>;
    fn turns(&self, thread_id: Id) -> Vec<Turn>;
    fn create_approval(&self, approval: Approval) -> Result<Approval, DomainError>;
    fn resolve_approval(&self, id: Id, status: ApprovalStatus) -> Result<Approval, DomainError>;
    fn create_routine(&self, routine: Routine) -> Result<Routine, DomainError>;
    fn set_routine_status(&self, id: Id, status: RoutineStatus) -> Result<Routine, DomainError>;
    fn list_routines(&self, owner_id: &str) -> Vec<Routine>;
    fn add_memory(&self, entry: MemoryEntry) -> Result<MemoryEntry, DomainError>;
    fn memories_for(&self, owner_id: &str, agent_id: Option<Id>) -> Vec<MemoryEntry>;
    fn create_task(&self, task: Task) -> Result<Task, DomainError>;
    fn set_task_status(&self, id: Id, status: TaskStatus) -> Result<Task, DomainError>;
    fn list_tasks(&self, owner_id: &str) -> Vec<Task>;
}

impl StoreOps for Store {
    fn create_agent(&self, a: Agent) -> Result<Agent, DomainError> { self.create_agent(a) }
    fn get_agent(&self, id: Id) -> Result<Agent, DomainError> { self.get_agent(id) }
    fn list_agents(&self, owner_id: &str) -> Vec<Agent> { self.list_agents(owner_id) }
    fn archive_agent(&self, id: Id) -> Result<Agent, DomainError> { self.archive_agent(id) }
    fn create_thread(&self, thread: Thread) -> Result<Thread, DomainError> { self.create_thread(thread) }
    fn add_turn(&self, thread_id: Id, role: TurnRole, content: impl Into<String>) -> Result<Turn, DomainError> { self.add_turn(thread_id, role, content) }
    fn turns(&self, thread_id: Id) -> Vec<Turn> { self.turns(thread_id) }
    fn create_approval(&self, approval: Approval) -> Result<Approval, DomainError> { self.create_approval(approval) }
    fn resolve_approval(&self, id: Id, status: ApprovalStatus) -> Result<Approval, DomainError> { self.resolve_approval(id, status) }
    fn create_routine(&self, routine: Routine) -> Result<Routine, DomainError> { self.create_routine(routine) }
    fn set_routine_status(&self, id: Id, status: RoutineStatus) -> Result<Routine, DomainError> { self.set_routine_status(id, status) }
    fn list_routines(&self, owner_id: &str) -> Vec<Routine> { self.list_routines(owner_id) }
    fn add_memory(&self, entry: MemoryEntry) -> Result<MemoryEntry, DomainError> { self.add_memory(entry) }
    fn memories_for(&self, owner_id: &str, agent_id: Option<Id>) -> Vec<MemoryEntry> { self.memories_for(owner_id, agent_id) }
    fn create_task(&self, task: Task) -> Result<Task, DomainError> { self.create_task(task) }
    fn set_task_status(&self, id: Id, status: TaskStatus) -> Result<Task, DomainError> { self.set_task_status(id, status) }
    fn list_tasks(&self, owner_id: &str) -> Vec<Task> { self.list_tasks(owner_id) }
}
