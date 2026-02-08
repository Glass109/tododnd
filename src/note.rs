use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Priority {
    Urgent,
    High,
    Medium,
    Low,
}

impl Priority {
    pub fn all() -> Vec<Priority> {
        vec![
            Priority::Urgent,
            Priority::High,
            Priority::Medium,
            Priority::Low,
        ]
    }
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Priority::Urgent => write!(f, "Urgente"),
            Priority::High => write!(f, "Alta"),
            Priority::Medium => write!(f, "Media"),
            Priority::Low => write!(f, "Baja"),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Note {
    pub(crate) title: String,
    pub(crate) description: Option<String>,
    pub(crate) priority: Priority,
    pub(crate) completed: bool,
}

impl Note {
    pub(crate) fn new(name: &str) -> Self {
        Note {
            title: String::from(name),
            description: None,
            priority: Priority::Low,
            completed: false,
        }
    }
    pub(crate) fn toggle_completion(&mut self) {
        self.completed = !self.completed
    }
}

impl fmt::Display for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = if self.completed { "✓" } else { "○" };
        write!(f, "[{}] {} ({})", status, self.title, self.priority)
    }
}
