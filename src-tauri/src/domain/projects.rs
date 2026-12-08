use serde::Serialize;
use crate::error::AppError;

#[derive(Debug, Clone, Serialize)]
pub struct Project {
    id: u64,
    title: String,
    tasks: Vec<Task>,
    next_id: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Task {
    id: u64,
    title: String,
    completed: bool
}

#[derive(Default)]
pub struct ProjectList {
    next_id: u64,
    projects: Vec<Project>
}

impl Project {
    pub fn new(id: u64, title: String) -> Project {
        Project {
            id,
            title,
            tasks: Vec::new(),
            next_id: 0
        }
    }
}

impl Task {
    pub fn new(id: u64, title: String) -> Task {
        Task {
            id,
            title,
            completed: false
        }
    }
}

impl ProjectList {
    pub fn new() -> ProjectList {
        ProjectList {
            next_id: 0,
            projects: Vec::new()
        }
    }

    pub fn add(&mut self, raw_title: &str) -> Result<Project, AppError> {
        let title = raw_title.trim();
        if title.is_empty() {
            return Err(AppError::EmptyTitle);
        }

        let project = Project::new(self.next_id, title.to_string());

        Ok(project)
    }
}