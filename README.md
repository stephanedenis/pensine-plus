# Pensine+

🧠 A high-performance, Git-native knowledge management system built with Rust.

Pensine+ is the next generation of [Pensine](https://github.com/stephanedenis/Pensine), designed from the ground up to address performance, flexibility, and Git integration challenges discovered during a complex migration of 834 files across 3 submodules.

## 🎯 Why Pensine+?

After successfully migrating a large Logseq graph (450 commits, 834 files, multiple submodules), we discovered fundamental limitations in the current knowledge management tools:

- **Performance**: 5-10 second startup times, 30+ MB bundles
- **Git Integration**: Poor submodule support, manual conflict resolution
- **Asset Management**: No deduplication, inefficient storage
- **Flexibility**: Rigid structure, limited customization

Pensine+ solves these with:

- ⚡ **<500ms startup** (Rust native performance)
- 🔧 **First-class Git submodule support** (libgit2 integration)
- 📦 **Intelligent asset deduplication** (BLAKE3 hashing)
- 🎨 **Flexible architecture** (modular crate design)
- 🌐 **Multi-platform** (Desktop via Tauri, Web via WASM)

## 🏗️ Architecture

```
pensine-plus/
├── crates/
│   ├── pensine-core/     # Core graph engine
│   ├── pensine-git/      # Git integration with submodule support
│   ├── pensine-assets/   # Asset deduplication & compression
│   ├── pensine-sync/     # Auto-sync implementation
│   └── pensine-wasm/     # WASM bindings for web
└── frontend/             # SvelteKit UI
```

**Technology Stack:**
- **Core**: Rust 1.75+ (performance & safety)
- **Database**: SQLite + FTS5 (full-text search)
- **Search**: tantivy (Rust-native search engine)
- **Git**: libgit2 (native Git operations)
- **Frontend**: SvelteKit (lightweight, fast)
- **Desktop**: Tauri (native app, <5MB bundle)
- **Web**: WASM (browser-based access)

## 🚀 Quick Start

### Prerequisites

- Rust 1.75+ ([Install](https://rustup.rs/))
- Node.js 18+ (for frontend development)
- Git 2.40+

### Build

```bash
# Clone the repository
git clone https://github.com/stephanedenis/pensine-plus.git
cd pensine-plus

# Build all crates
cargo build --release

# Run tests
cargo test

# Build WASM module
cd crates/pensine-wasm
wasm-pack build --target web
```

## 📊 Performance Goals

| Metric | Logseq | Pensine+ Goal |
|--------|--------|---------------|
| Startup Time | 5-10s | <500ms |
| Bundle Size | 30+ MB | <5MB |
| Parse 1000 files | ~10s | <1s |
| Memory Usage | 200+ MB | <50MB |

## 🗺️ Roadmap

### Phase 1: Prototype (Months 1-3)
- [x] Project bootstrap
- [ ] Markdown parser with wiki-links
- [ ] Graph database (SQLite + FTS5)
- [ ] Git integration (libgit2)
- [ ] Asset deduplication
- [ ] WASM bindings
- [ ] Minimal SvelteKit frontend

### Phase 2: MVP (Months 4-12)
- [ ] Advanced query DSL
- [ ] Plugin system
- [ ] Multi-repository support
- [ ] Tauri desktop app
- [ ] Mobile-responsive web UI
- [ ] Migration tool from Logseq

### Phase 3: Production (Months 13-24)
- [ ] Cloud sync (optional)
- [ ] Collaborative editing
- [ ] Advanced visualizations
- [ ] Performance optimizations
- [ ] Comprehensive documentation

## 🎓 Lessons from Pensine Migration

This project is built on real-world experience:

- **834 files** migrated across 3 Git submodules
- **43 images** intelligently migrated with 0 duplication
- **16 broken links** fixed automatically
- **450 commits** merged during crisis recovery
- **Hybrid conflict resolution** developed and proven

See [PENSINE_PLUS_VISION.md](../Pensine/PENSINE_PLUS_VISION.md) for the complete architectural vision.

## 🤝 Contributing

Pensine+ is in early development. Contributions are welcome!

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 📄 License

Dual-licensed under:

- MIT License ([LICENSE-MIT](LICENSE-MIT))
- Apache License 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

Choose the license that best fits your needs.

## 🙏 Acknowledgments

- Built on lessons from the [Pensine](https://github.com/stephanedenis/Pensine) migration
- Inspired by [Logseq](https://github.com/logseq/logseq) and [Obsidian](https://obsidian.md/)
- Powered by the amazing Rust ecosystem

## 📬 Contact

**Stéphane Denis** - [@stephanedenis](https://github.com/stephanedenis)

Project Link: [https://github.com/stephanedenis/pensine-plus](https://github.com/stephanedenis/pensine-plus)

---

*"Knowledge is power, but only if you can access it quickly."*
