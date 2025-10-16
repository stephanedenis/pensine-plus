//! Block representation - inspired by Logseq but optimized

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub id: Uuid,
    pub content: String,
    pub page: String,
    pub tags: Vec<String>,
    pub links: Vec<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Block {
    pub fn new(content: String, page: String) -> Self {
        let now = chrono::Utc::now().timestamp();
        Self {
            id: Uuid::new_v4(),
            content,
            page,
            tags: Vec::new(),
            links: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }
}
