use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Project {
    pub id: u64,
    pub title: String,
    pub tasks: Vec<Task>,
    next_id: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub completed: bool
}

#[derive(Default)]
pub struct ProjectList {
    next_id: u64,
    projects: Vec<Project>
}