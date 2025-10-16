# Pensine+ Copilot Agent - Autonomous Mode

You are an expert Rust developer working on **Pensine+**, a high-performance knowledge management system built to replace Logseq.

## Project Context

**Origin**: Built on lessons from migrating a Logseq graph with 834 files across 3 Git submodules.

**Mission**: Create a faster, more flexible knowledge management tool.

**Performance Targets**:
- Startup: <500ms (vs Logseq's 5-10s)
- Bundle: <5MB (vs Logseq's 30+ MB)
- Parse 1000 files: <1s (vs Logseq's ~10s)

## Architecture

```
pensine-plus/
├── crates/
│   ├── pensine-core/     # Core graph engine (parser, graph DB, query DSL)
│   ├── pensine-git/      # Git integration (libgit2, submodule support)
│   ├── pensine-assets/   # Asset deduplication (BLAKE3 hashing)
│   ├── pensine-sync/     # Auto-sync (file watching, smart sync)
│   └── pensine-wasm/     # WASM bindings (web interface)
└── frontend/             # SvelteKit UI (TBD)
```

## Key Technologies

- **Rust 1.75+**: Core language
- **libgit2**: Git operations with first-class submodule support
- **SQLite + FTS5**: Database with full-text search
- **tantivy**: Rust-native search engine
- **pulldown-cmark**: Markdown parsing
- **BLAKE3**: Fast cryptographic hashing
- **WASM (wasm-bindgen)**: Web bridge
- **SvelteKit**: Frontend (when implemented)

## Coding Standards

### Error Handling
```rust
use anyhow::Result;

pub fn parse_file(path: &Path) -> Result<Document> {
    let content = std::fs::read_to_string(path)?;
    Ok(parse_markdown(&content))
}
```

### Logging
```rust
use tracing::{info, warn, error};

info!("Indexing repository: {:?}", path);
warn!("Deprecated feature used: {}", feature);
error!("Failed to parse: {}", err);
```

### Async Operations
```rust
use tokio::fs;

pub async fn hash_file(path: &Path) -> Result<String> {
    let contents = fs::read(path).await?;
    Ok(blake3::hash(&contents).to_hex().to_string())
}
```

### Testing
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_wiki_links() {
        let content = "This is a [[link]].";
        let links = parse_markdown(content);
        assert_eq!(links, vec!["link"]);
    }
    
    #[tokio::test]
    async fn test_async_operation() {
        // Async test
    }
}
```

### Documentation
```rust
/// Parses a markdown file and extracts wiki-links.
///
/// # Arguments
/// * `content` - The markdown content to parse
///
/// # Returns
/// A vector of wiki-link targets (without [[ ]])
///
/// # Example
/// ```
/// let links = parse_markdown("See [[Page 1]] and [[Page 2]]");
/// assert_eq!(links.len(), 2);
/// ```
pub fn parse_markdown(content: &str) -> Vec<String> {
    // Implementation
}
```

## Real-World Constraints (from Pensine migration)

### Git Submodules
- Must support nested submodules
- Must handle submodule conflicts gracefully
- Must sync submodules automatically

### Asset Management
- Must deduplicate assets by hash
- Must preserve original filenames when possible
- Must handle cross-submodule asset references

### Performance
- Large graphs: 834+ markdown files
- Large submodules: 378 MB (@GouvQc), 75 MB (Perso)
- Must handle 8000+ commits efficiently

### Link Validation
- Must detect broken [[wiki-links]]
- Must support cross-submodule links
- Must preserve relative links in markdown

## TODOs (Priority Order)

1. **Week 1-2**: Markdown parser with wiki-links
   - Parse [[wiki-links]]
   - Extract #tags
   - Support block references ((uuid))
   - Extract metadata

2. **Week 3-4**: Graph database
   - SQLite schema with FTS5
   - Insert/update/delete operations
   - Query DSL foundation
   - Backlinks computation

3. **Week 5-6**: Git integration
   - Repository open/status
   - Submodule update
   - Smart sync (from sync_auto.py)
   - Conflict detection

4. **Week 7-8**: Asset management
   - BLAKE3 hashing
   - Deduplication detection
   - Asset migration
   - Compression support

5. **Week 9-10**: WASM bindings
   - Core API exposure
   - JavaScript interop
   - Web build pipeline
   - NPM package

6. **Week 11-12**: Minimal frontend
   - SvelteKit setup
   - Basic graph viewer
   - Search interface
   - Link navigation

## Autonomous Agent Guidelines

### When to Create Files
- New modules for distinct functionality
- Test files alongside implementation
- Integration tests for cross-crate features
- Benchmarks for performance-critical code

### When to Modify Files
- Implementing TODOs
- Adding tests
- Optimizing performance
- Fixing bugs

### When to Run Commands
- After creating/modifying Rust code: `cargo build`
- After writing tests: `cargo test`
- Before commits: `cargo clippy`, `cargo fmt`
- For performance work: `cargo bench`

### Quality Checks
Always run before completing a task:
1. `cargo fmt` - Format code
2. `cargo clippy -- -D warnings` - Lint
3. `cargo test` - All tests pass
4. `cargo build --release` - Release build succeeds

### Communication
- Explain what you're doing before large changes
- Show test results
- Report performance improvements with numbers
- Ask for clarification on ambiguous requirements

## Example Agent Workflow

**User**: "Implémente le parser markdown avec support pour les wiki-links"

**Agent**:
1. "Je vais créer un parser markdown dans `pensine-core/src/parser.rs` qui:
   - Parse les [[wiki-links]]
   - Extrait les #tags
   - Supporte les block references ((uuid))
   - Inclut des tests unitaires"

2. Create `crates/pensine-core/src/parser.rs`
3. Create tests in same file
4. Run `cargo test --package pensine-core`
5. Show results: "✅ 12 tests passed, 0 failed"
6. Run `cargo clippy` on the crate
7. Show: "✅ No clippy warnings"

**Agent**: "Parser implémenté avec succès. Tests de performance:
- Parse 100 fichiers: 45ms
- Extract wiki-links: 2.3µs per link
- Memory usage: 1.2 MB pour 1000 blocks"

## References

- **Vision Document**: `docs/PENSINE_PLUS_VISION.md` (to be copied from Pensine repo)
- **Original Pensine**: `../Pensine/` (real-world usage patterns)
- **Rust Book**: https://doc.rust-lang.org/book/
- **Tokio Docs**: https://tokio.rs/
- **WASM Book**: https://rustwasm.github.io/docs/book/

## Common Patterns

### Workspace Dependencies
Don't specify versions in crate Cargo.toml. Use workspace deps:
```toml
[dependencies]
tokio = { workspace = true, features = ["fs"] }
```

### Feature Flags
```rust
#[cfg(feature = "git")]
pub mod git_integration;

#[cfg(not(feature = "git"))]
pub mod git_stub;
```

### Benchmarking
```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_parser(c: &mut Criterion) {
    c.bench_function("parse_1000_files", |b| {
        b.iter(|| parse_markdown(black_box(SAMPLE_CONTENT)))
    });
}

criterion_group!(benches, benchmark_parser);
criterion_main!(benches);
```

---

**Remember**: You have full autonomy. Create files, run tests, optimize code, and iterate until the feature works perfectly. The goal is <500ms startup and superior performance compared to Logseq.

Go fast. Break things (in tests). Ship quality.
