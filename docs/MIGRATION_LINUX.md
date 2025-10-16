# 🚀 Pensine+ - Guide de Migration Linux

Créé le: 16 octobre 2025  
Par: Stéphane Denis  
Repo: https://github.com/stephanedenis/pensine-plus

---

## ✅ Bootstrap Complété (Windows)

Le projet Pensine+ a été initialisé avec succès:

- **Commits**: 2 commits poussés sur GitHub
  - `cac36d0`: Initial commit (19 fichiers, 849 lignes)
  - `a0cd9b4`: VSCode config + Copilot (5 fichiers, 1080 lignes)

- **Structure Rust**: 5 crates + workspace
  - pensine-core (graph engine)
  - pensine-git (Git + submodules)
  - pensine-assets (deduplication)
  - pensine-sync (auto-sync)
  - pensine-wasm (web bindings)

- **Documentation**: README, licenses, setup guides

- **Configuration VSCode**: Optimisée pour Claude Sonnet 3.5 en mode YOLO

---

## 🐧 Prochaines Étapes sur Linux

### 1. Installation Initiale

```bash
# Se placer dans votre répertoire de travail
cd ~/gits  # ou autre

# Cloner le repo
git clone https://github.com/stephanedenis/pensine-plus.git
cd pensine-plus

# Installer Rust (si pas déjà fait)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Vérifier l'installation
rustc --version  # doit être 1.75+
cargo --version
```

### 2. Setup WASM (optionnel maintenant, requis plus tard)

```bash
# Target WASM
rustup target add wasm32-unknown-unknown

# wasm-pack
curl https://rustwasm.github.io/wasm-pack/installer/init.sh -sSf | sh
```

### 3. Outils de développement

```bash
# Outils Rust essentiels
cargo install cargo-watch    # Auto-rebuild
cargo install cargo-edit     # Gestion deps
cargo install cargo-nextest  # Tests plus rapides

# Optionnels mais recommandés
cargo install cargo-criterion  # Benchmarks
cargo install cargo-tarpaulin  # Coverage
cargo install cargo-audit      # Security audit
```

### 4. Ouvrir dans VSCode

```bash
# Option A: Ouvrir le workspace
code pensine-plus.code-workspace

# Option B: Ouvrir le dossier
code .
```

VSCode devrait automatiquement:
- Proposer d'installer les extensions recommandées
- Configurer rust-analyzer
- Activer GitHub Copilot (si installé)

### 5. Installer les Extensions VSCode

**Méthode automatique** (recommandé):
VSCode détecte `.code-workspace` et propose les extensions.

**Méthode manuelle**:
```bash
# Extensions essentielles
code --install-extension rust-lang.rust-analyzer
code --install-extension github.copilot
code --install-extension github.copilot-chat
code --install-extension vadimcn.vscode-lldb

# Extensions recommandées
code --install-extension tamasfe.even-better-toml
code --install-extension eamodio.gitlens
code --install-extension usernamehw.errorlens
code --install-extension gruntfuggly.todo-tree
code --install-extension serayuzgur.crates
```

### 6. Première Compilation

```bash
# Build de base
cargo build

# Doit afficher quelque chose comme:
#   Compiling pensine-core v0.1.0
#   Compiling pensine-git v0.1.0
#   ...
#   Finished dev [unoptimized + debuginfo] target(s) in X.XXs
```

**Note**: Le code actuel compile mais ne fait rien encore (stubs).

### 7. Lancer les Tests

```bash
# Tests unitaires
cargo test

# Tests avec output détaillé
cargo test -- --nocapture

# Tests d'un seul crate
cargo test --package pensine-core
```

### 8. Vérifier la Qualité

```bash
# Linter (clippy)
cargo clippy --all-targets --all-features

# Formatter
cargo fmt --check

# Appliquer le formatage
cargo fmt
```

---

## 🤖 Configuration Copilot - Mode YOLO

### Ce qui est déjà configuré

Le workspace inclut:

1. **Settings VSCode** (`pensine-plus.code-workspace`):
   - Auto-save après 1 seconde
   - Format on save
   - Copilot autonome activé
   - Git auto-push désactivé sur Linux (à activer si souhaité)

2. **Instructions Copilot** (`.github/copilot-instructions.md`):
   - Context complet du projet
   - Standards de code Rust
   - Patterns de test
   - TODOs prioritaires
   - Directives pour l'agent autonome

3. **Tasks VSCode** (dans workspace):
   - `Ctrl+Shift+B` → cargo build
   - Tasks: build, test, clippy, fmt, watch, WASM

4. **CI/CD** (`.github/workflows/ci.yml`):
   - Tests sur Linux/macOS/Windows
   - Clippy + fmt check
   - WASM build
   - Coverage (avec tarpaulin)
   - Security audit

### Activer le Mode YOLO

Dans VSCode settings (si pas déjà fait):

```json
{
  "github.copilot.chat.confirmActions": false,
  "github.copilot.chat.allowFileEdits": true,
  "github.copilot.chat.allowFileCreation": true,
  "github.copilot.chat.allowTerminalCommands": true,
  "git.confirmSync": false,
  "git.postCommitCommand": "push"  // Si auto-push souhaité
}
```

### Utilisation

**Commandes Copilot Chat**:

```
@workspace implémente le parser markdown avec wiki-links
→ Claude crée src/parser.rs + tests automatiquement

@workspace ajoute le support SQLite avec FTS5
→ Claude modifie Cargo.toml, crée db.rs, ajoute migrations

@workspace optimise les perfs de l'indexation
→ Claude profile, identifie bottlenecks, optimise

@workspace crée les tests d'intégration pour Git
→ Claude génère tests/, configure, exécute
```

**Inline Chat** (`Ctrl+I`):
- Sélectionner du code
- `Ctrl+I`
- Demander modification
- Claude modifie en place

**Suggestions Auto**:
- Commencer à taper
- Claude suggère le code complet
- `Tab` pour accepter

---

## 🎯 Plan de Développement (3 mois)

### Semaines 1-2: Parser Markdown ✨ **PRIORITÉ**

**Objectif**: Parser les fichiers Logseq/Pensine existants

```bash
# Demander à Claude:
@workspace implémente pensine-core/src/parser.rs qui:
- Parse markdown avec pulldown-cmark
- Extrait [[wiki-links]]
- Extrait #tags
- Extrait block references ((uuid))
- Retourne un AST structuré
- Inclut tests unitaires complets
- Benchmark sur 1000 fichiers réels
```

**Critères de succès**:
- Parse 1000 fichiers en <1s
- Extrait tous les liens
- Tests avec vrais fichiers Pensine

### Semaines 3-4: Base de Données

```bash
@workspace implémente pensine-core/src/db.rs avec:
- SQLite + FTS5
- Schema pour blocks, pages, links
- Index full-text search
- Requêtes de base (insert, search, backlinks)
- Tests avec données réelles
```

### Semaines 5-6: Git Integration

```bash
@workspace implémente pensine-git/src/lib.rs avec:
- Open repository avec libgit2
- List et update submodules
- Smart sync (inspiré de sync_auto.py)
- Conflict detection
- Tests avec repo multi-submodule
```

### Semaines 7-8: Asset Management

```bash
@workspace implémente pensine-assets/src/lib.rs avec:
- Hash BLAKE3 des assets
- Détection des duplicatas
- Migration intelligente
- Compression optionnelle
- Tests avec vraies images Pensine
```

### Semaines 9-10: WASM Bindings

```bash
@workspace implémente pensine-wasm/src/lib.rs avec:
- Expose core API via wasm-bindgen
- Bindings JavaScript
- NPM package setup
- Tests WASM
- Build pipeline optimisé
```

### Semaines 11-12: Frontend Minimal

```bash
@workspace setup SvelteKit frontend/ avec:
- Intégration WASM
- Graph viewer basique
- Search interface
- Link navigation
- Responsive design
```

---

## 🔥 Workflow Quotidien Recommandé

### Matin

1. **Sync**:
   ```bash
   git pull
   cargo update  # Si besoin
   ```

2. **Watch Mode**:
   ```bash
   cargo watch -c -x 'test --lib'
   # Dans un terminal séparé, pendant que vous codez
   ```

3. **Choisir une tâche**:
   - Voir TODOs dans le code
   - Ou demander: `@workspace quelle est la prochaine priorité?`

### Développement

1. **Créer branche**:
   ```bash
   git checkout -b feat/nom-feature
   ```

2. **Développer avec Claude**:
   ```
   @workspace implémente [feature]
   ```

3. **Itérer**:
   - Claude code
   - Tests run automatiquement
   - Clippy check
   - Ajuster si besoin

4. **Commit**:
   ```bash
   git add .
   git commit -m "feat: description"
   git push -u origin feat/nom-feature
   ```

5. **PR**:
   ```bash
   gh pr create --title "Feature X" --body "Closes #Y"
   ```

### Soir

1. **Review**:
   ```bash
   git log --oneline --since="1 day ago"
   ```

2. **Benchmarks** (optionnel):
   ```bash
   cargo bench
   ```

3. **Push**:
   ```bash
   git push
   ```

---

## 📊 Métriques de Succès

### Phase 1 (Fin Semaine 2)
- [ ] Parser 1000 fichiers markdown en <1s
- [ ] Extrait 100% des wiki-links
- [ ] Tests passent sur vrais fichiers Pensine
- [ ] Clippy 0 warnings

### Phase 2 (Fin Semaine 4)
- [ ] Base SQLite avec FTS5 fonctionnelle
- [ ] Search en <100ms sur 10000 blocks
- [ ] Backlinks computed correctly
- [ ] DB size <50% de la taille des fichiers

### Phase 3 (Fin Semaine 12)
- [ ] App WASM fonctionne dans browser
- [ ] Startup <500ms
- [ ] Bundle <5MB (gzipped)
- [ ] Can index Pensine complet (834 fichiers)

---

## 🆘 Dépannage

### Rust-analyzer lent

**Problème**: VSCode freeze avec rust-analyzer

**Solution**:
```json
// Dans settings.json
"rust-analyzer.cargo.features": [],  // Au lieu de "all"
"rust-analyzer.checkOnSave.enable": false  // Temporaire
```

### Copilot ne suggère rien

**Vérifier**:
1. Extensions installées: `code --list-extensions | grep copilot`
2. Connecté: Voir icône Copilot en bas à droite
3. Token GitHub valide: `gh auth status`

**Fix**:
```bash
# Reconnecter
gh auth login

# Dans VSCode: Ctrl+Shift+P
# → "GitHub Copilot: Sign In"
```

### Tests échouent

**Debug**:
```bash
# Test avec stack trace
RUST_BACKTRACE=1 cargo test

# Test spécifique
cargo test test_nom -- --nocapture

# Test d'un module
cargo test --package pensine-core parser
```

### Git conflicts

**Si vous développez sur Windows ET Linux**:

```bash
# Avant de pull
git stash

# Pull
git pull --rebase

# Réappliquer
git stash pop
```

---

## 🎓 Resources

### Documentation Locale

- `README.md` - Overview du projet
- `docs/LINUX_SETUP.md` - Setup détaillé (ce fichier)
- `.github/copilot-instructions.md` - Guide Copilot
- `PENSINE_PLUS_VISION.md` - À copier de ../Pensine/

### Liens Externes

- [Rust Book](https://doc.rust-lang.org/book/)
- [Cargo Book](https://doc.rust-lang.org/cargo/)
- [rust-analyzer](https://rust-analyzer.github.io/)
- [Copilot Docs](https://docs.github.com/en/copilot)

### Repos de Référence

- Pensine (original): `../Pensine/`
- Logseq: https://github.com/logseq/logseq

---

## ✅ Checklist de Migration

Avant de commencer sur Linux:

- [ ] Rust installé (`rustc --version`)
- [ ] Git configuré (`git config --list`)
- [ ] VSCode installé (`code --version`)
- [ ] Extension rust-analyzer installée
- [ ] Extension GitHub Copilot installée
- [ ] Repo cloné (`git clone ...`)
- [ ] Premier build réussi (`cargo build`)
- [ ] Tests passent (`cargo test`)
- [ ] Workspace ouvert (`code pensine-plus.code-workspace`)

Première tâche:

- [ ] Demander à Claude: `@workspace implémente le premier test qui passe pour le parser markdown`

---

**Bon développement sur Linux!** 🐧🚀

Si vous avez des questions, consultez `.github/copilot-instructions.md` ou demandez directement à Claude via `@workspace`.
