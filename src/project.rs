use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementKind {
    Heading,
    Paragraph,
    Button,
    Section,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Element {
    pub id: u64,
    pub kind: ElementKind,
    pub name: String,
    pub content: String,
}

impl Element {
    pub fn new(kind: ElementKind, name: &str, content: &str) -> Self {
        Self {
            id: next_id(),
            kind,
            name: name.to_owned(),
            content: content.to_owned(),
        }
    }

    pub fn label(&self) -> String {
        format!("{} — {}", self.name, self.content)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub elements: Vec<Element>,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            name: "Meu primeiro site".to_owned(),
            elements: Vec::new(),
        }
    }
}

impl Project {
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let json = serde_json::to_string_pretty(self)
            .map_err(io::Error::other)?;
        fs::write(path, json)
    }
}

fn next_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT_ID: AtomicU64 = AtomicU64::new(1);
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}
