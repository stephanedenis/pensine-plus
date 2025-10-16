//! Pensine+ Core Engine
//! 
//! High-performance knowledge management core built with Rust.
//! Based on lessons learned from Pensine migration (Oct 2025).

pub mod block;
pub mod graph;
pub mod parser;
pub mod query;

use std::path::Path;
use anyhow::Result;

/// Pensine+ Core API
pub struct PensineCore {
    graph: graph::Graph,
}

impl PensineCore {
    /// Create a new Pensine instance from a directory
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        let graph = graph::Graph::new(path)?;
        Ok(Self { graph })
    }

    /// Index all markdown files in the repository
    pub fn index(&mut self) -> Result<()> {
        self.graph.index()
    }

    /// Search for blocks matching query
    pub fn search(&self, query: &str) -> Result<Vec<block::Block>> {
        self.graph.search(query)
    }

    /// Get backlinks for a page
    pub fn backlinks(&self, page: &str) -> Result<Vec<String>> {
        self.graph.backlinks(page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_workflow() {
        // TODO: Implement based on Pensine real-world usage
    }
}
