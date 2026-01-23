use serde::{Deserialize, Serialize};
use std::fmt;

// ✅ Project Struct (No more rename rule!)
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub state: Option<String>, // We keep this optional just in case
}

impl fmt::Display for Project {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} [{}]",
            self.name,
            self.state.as_deref().unwrap_or("Unknown")
        )
    }
}

// ✅ TimeEntry Struct
// I removed the rename rule here too, assuming the API is consistent.
#[derive(Debug, Serialize, Deserialize)]
pub struct TimeEntry {
    pub id: String,
    pub project_id: Option<String>, // Changed to Option just to be safe
    pub hours: f64,
    pub description: Option<String>,
    pub date: String,
    pub project: Option<Project>,
}
