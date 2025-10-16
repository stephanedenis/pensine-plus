//! Graph database implementation

use anyhow::Result;
use std::path::{Path, PathBuf};
use crate::block::Block;

pub struct Graph {
    root: PathBuf,
}

impl Graph {
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        Ok(Self {
            root: path.as_ref().to_path_buf(),
        })
    }

    pub fn index(&mut self) -> Result<()> {
        // TODO: Walk directory and parse markdown files
        tracing::info!("Indexing repository: {:?}", self.root);
        Ok(())
    }

    pub fn search(&self, _query: &str) -> Result<Vec<Block>> {
        // TODO: Implement FTS5 search
        Ok(Vec::new())
    }

    pub fn backlinks(&self, _page: &str) -> Result<Vec<String>> {
        // TODO: Implement backlinks from index
        Ok(Vec::new())
    }
}
