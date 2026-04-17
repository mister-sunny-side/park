# park 🔥

Rust monorepo for **Sunny Side Technologies** — AI systems that create peace, prosperity, and love.

## Quick Start

```bash
# 1. Install mise (if not already)
curl https://mise.run | sh

# 2. Install toolchain
mise install

# 3. Build
cargo build --workspace
```

## Workspace Structure

```
park/
├── crates/
│   ├── web/          # park-web: axum server, serves static site from markdown
│   └── common/       # park-common: shared types (frontmatter, theme config)
├── docs/
│   ├── src/          # Website content (markdown → HTML at build time)
│   └── planning/     # PRDs, issues, tasks
├── docker/           # Dockerfile + compose for deployment
├── skills/           # Agent pipeline skills
└── mise.toml         # Toolchain versions (Rust, etc.)
```

## Crates

| Crate | Type | Purpose |
|-------|------|---------|
| `park-web` | binary | Axum HTTP server: renders markdown content via askama templates |
| `park-common` | library | Shared types: frontmatter parsing, theme config |
