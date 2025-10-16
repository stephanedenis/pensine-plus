# Pensine+ Development Setup (Linux)

## 🚀 Quick Start

### 1. Prerequisites

```bash
# Rust (1.75+)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# WASM toolchain
rustup target add wasm32-unknown-unknown
cargo install wasm-pack

# Additional tools
cargo install cargo-watch cargo-edit cargo-nextest

# Node.js (for frontend)
curl -fsSL https://deb.nodesource.com/setup_20.x | sudo -E bash -
sudo apt-get install -y nodejs

# VSCode (if not installed)
wget -qO- https://packages.microsoft.com/keys/microsoft.asc | gpg --dearmor > packages.microsoft.gpg
sudo install -o root -g root -m 644 packages.microsoft.gpg /etc/apt/trusted.gpg.d/
sudo sh -c 'echo "deb [arch=amd64,arm64,armhf signed-by=/etc/apt/trusted.gpg.d/packages.microsoft.gpg] https://packages.microsoft.com/repos/code stable main" > /etc/apt/sources.list.d/vscode.list'
sudo apt update
sudo apt install code
```

### 2. Clone and Open

```bash
cd ~/gits  # ou votre répertoire préféré
git clone https://github.com/stephanedenis/pensine-plus.git
cd pensine-plus

# Ouvrir le workspace VSCode
code pensine-plus.code-workspace
```

### 3. Install VSCode Extensions

VSCode devrait vous proposer d'installer les extensions recommandées automatiquement.

**Essentielles:**
- `rust-lang.rust-analyzer` - Rust LSP
- `github.copilot` - GitHub Copilot
- `github.copilot-chat` - Copilot Chat (Claude Sonnet 3.5)
- `vadimcn.vscode-lldb` - Debugger
- `tamasfe.even-better-toml` - TOML support

**Recommandées:**
- `eamodio.gitlens` - Git superpowers
- `usernamehw.errorlens` - Inline error display
- `gruntfuggly.todo-tree` - Track TODOs

Ou installez tout en une commande:
```bash
code --install-extension rust-lang.rust-analyzer
code --install-extension github.copilot
code --install-extension github.copilot-chat
code --install-extension vadimcn.vscode-lldb
code --install-extension tamasfe.even-better-toml
code --install-extension eamodio.gitlens
code --install-extension usernamehw.errorlens
code --install-extension gruntfuggly.todo-tree
code --install-extension serayuzgur.crates
```

### 4. Verify Setup

```bash
# Test Rust compilation
cargo build
cargo test

# Test clippy (linter)
cargo clippy --all-targets --all-features

# Test formatting
cargo fmt --check

# Test WASM build
cd crates/pensine-wasm
wasm-pack build --target web
cd ../..
```

## 🤖 GitHub Copilot - Mode YOLO

### Configuration Claude Sonnet 3.5

Le workspace est configuré pour **autonomie maximale**:

**Settings activés:**
- ✅ Auto-completions activées
- ✅ Agent en mode autonome
- ✅ Édition de fichiers sans confirmation
- ✅ Création de fichiers sans confirmation
- ✅ Commandes terminal sans confirmation
- ✅ Git push automatique après commit
- ✅ Auto-save après 1 seconde

### Utilisation

**Dans le chat Copilot (@workspace):**

```
@workspace implémente le parser markdown avec wiki-links
→ Claude va créer/modifier les fichiers automatiquement

@workspace ajoute les tests pour le module graph
→ Tests créés et exécutés automatiquement

@workspace optimise les performances de l'indexation
→ Analyse, propose, implémente, teste

@workspace crée la structure de la base de données SQLite
→ Génère le schéma, les migrations, les tests
```

**Mode Agent Autonome:**
1. Posez une question complexe
2. Claude décompose en sous-tâches
3. Exécute chaque étape (édition, compilation, tests)
4. Vous montre le résultat final

**Raccourcis utiles:**
- `Ctrl+I` - Inline chat (édition rapide)
- `Ctrl+Shift+I` - Copilot chat panel
- `Ctrl+Enter` - Accepter suggestion Copilot
- `Alt+]` - Suggestion suivante
- `Alt+[` - Suggestion précédente

## 🔧 Development Workflow

### Continuous Testing

```bash
# Watch mode - rebuild on changes
cargo watch -x 'test --lib'

# Watch with clear terminal
cargo watch -c -x 'test --lib'

# Watch specific crate
cargo watch -p pensine-core -x test
```

### Debugging

1. Placer un breakpoint (clic gauche dans la marge)
2. `F5` pour lancer le debugger
3. Configurations disponibles:
   - "Debug pensine-core" - Debug la lib
   - "Debug unit tests" - Debug les tests

### Git Workflow (Auto-sync)

Avec la config YOLO, Git est semi-automatique:

```bash
# Le workflow normal
git add .
git commit -m "feat: implement X"
# → push automatique vers origin

# Si vous voulez désactiver l'auto-push:
# Modifier .vscode/settings.json
# "git.postCommitCommand": "none"
```

### Tasks (Ctrl+Shift+B)

Tâches préconfigurées:
- **cargo build** (défaut) - Build rapide
- **cargo build --release** - Build optimisé
- **cargo test** - Tous les tests
- **cargo clippy** - Linter
- **cargo fmt** - Formatter
- **cargo watch** - Mode watch
- **WASM build** - Build pensine-wasm

## 🎯 Recommended Workflow

### Phase 1: Core Development (Semaines 1-4)

```bash
# 1. Ouvrir une issue GitHub
gh issue create --title "Implement markdown parser" --body "..."

# 2. Créer une branche
git checkout -b feat/markdown-parser

# 3. Demander à Claude
@workspace implémente un parser markdown qui:
- Parse les wiki-links [[page]]
- Extrait les tags #tag
- Supporte les block references ((uuid))
- Génère un AST
- Inclut les tests unitaires

# 4. Claude travaille en autonomie
# → Crée src/parser.rs
# → Crée tests/parser_tests.rs
# → Lance cargo test
# → Affiche les résultats

# 5. Review et ajustements
@workspace optimise les regex pour 10x performance

# 6. Commit et push (semi-auto)
git add .
git commit -m "feat: markdown parser with wiki-links"
# → push automatique

# 7. Créer PR
gh pr create --title "Markdown parser" --body "Closes #X"
```

### Phase 2: Integration Testing

```bash
# Test avec le vrai Pensine
@workspace crée un test d'intégration qui:
- Clone le repo Pensine dans /tmp
- Parse tous les fichiers markdown
- Vérifie que tous les liens sont valides
- Benchmark le temps de parsing

# Claude génère tests/integration/pensine_real_world.rs
# Et l'exécute automatiquement
```

## 📊 Performance Monitoring

Le workspace inclut des benchmarks:

```bash
# Installer criterion
cargo install cargo-criterion

# Lancer les benchmarks
cargo criterion

# Comparer avec baseline
cargo criterion --save-baseline main
# ... faire des changements ...
cargo criterion --baseline main
```

## 🔍 Code Quality

### Pre-commit Hooks

```bash
# Installer pre-commit (recommandé)
pip install pre-commit
pre-commit install

# Le hook va:
# - cargo fmt
# - cargo clippy
# - cargo test
# Avant chaque commit
```

### CI/CD

Le repo inclut `.github/workflows/ci.yml` (à créer):

```yaml
# @workspace crée un workflow GitHub Actions qui:
# - Teste sur Linux/macOS/Windows
# - Vérifie clippy et fmt
# - Build WASM
# - Génère coverage
# - Déploie docs
```

## 🚀 YOLO Mode - Best Practices

### Quand l'utiliser

✅ **Bon pour:**
- Prototypage rapide
- Refactoring avec tests
- Génération de boilerplate
- Exploration d'APIs
- Apprentissage de Rust

⚠️ **Attention avec:**
- Code critique de sécurité
- Modifications de DB en prod
- Grosses migrations de code
- Changements d'API publique

### Safety Net

Même en mode YOLO, vous avez:
1. **Git** - `git reset --hard HEAD` si problème
2. **Tests** - Exécutés automatiquement
3. **Clippy** - Détecte les erreurs courantes
4. **Rust compiler** - Empêche les bugs mémoire
5. **Review** - Vous pouvez toujours review les changements

### Commandes de sécurité

```bash
# Voir les changements avant commit
git diff

# Annuler les changements non commités
git restore .

# Revenir au dernier commit
git reset --hard HEAD

# Créer un snapshot avant grosse opération
git branch backup-$(date +%Y%m%d-%H%M%S)
```

## 🎓 Learning Resources

### Rust
- [The Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings](https://github.com/rust-lang/rustlings) - Exercises

### Performance
- [The Rust Performance Book](https://nnethercote.github.io/perf-book/)
- [Criterion.rs](https://github.com/bheisler/criterion.rs) - Benchmarking

### WASM
- [Rust and WebAssembly](https://rustwasm.github.io/docs/book/)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/)

## 🐛 Troubleshooting

### rust-analyzer est lent

```bash
# Dans VSCode settings.json
"rust-analyzer.cargo.features": [], // Au lieu de "all"
"rust-analyzer.checkOnSave.allTargets": false
```

### WASM build échoue

```bash
# Réinstaller wasm-pack
cargo install wasm-pack --force

# Vérifier target
rustup target list --installed | grep wasm32
```

### Copilot ne répond pas

1. Vérifier connexion: `Ctrl+Shift+P` → "GitHub Copilot: Check Status"
2. Recharger VSCode: `Ctrl+Shift+P` → "Developer: Reload Window"
3. Se reconnecter: `Ctrl+Shift+P` → "GitHub Copilot: Sign In"

## 📝 Next Steps

Après setup:

1. **Lire PENSINE_PLUS_VISION.md** - Comprendre l'architecture
2. **Explorer le code** - Lire les commentaires et TODOs
3. **Premier task**: `@workspace implémente le premier test qui passe`
4. **Itérer rapidement** avec Claude en mode YOLO

Bon développement! 🚀
