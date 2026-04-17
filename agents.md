# agents.md — park workspace root

## Decisions

- **2026-04-17**: Monorepo workspace established.
  - Workspace resolver 3 (Rust 2024 edition)
  - Crate naming: moltis pattern (short dir names, `park-` package prefix)
  - `park-web`: axum 0.8 server, askama templates, build-time markdown→HTML
  - `park-common`: shared types (Frontmatter, ThemeConfig)
  - `park-e2e`: playwright-rs integration tests against running container
  - Theme system: `crates/web/theme.toml` → CSS custom properties
  - Docker: multi-stage build, debian:bookworm-slim runtime, port 3000
  - Toolchain: mise (rust 1.88)
  - Content: `docs/src/*.md` with YAML frontmatter
  - Planning: `docs/planning/<feature>/prd-NNN-<name>.md`

## Crate Ownership

| Crate | Owner | Status |
|-------|-------|--------|
| park-web | shmoops | implemented |
| park-common | shmoops | implemented |
| park-e2e | shmoops | implemented |
