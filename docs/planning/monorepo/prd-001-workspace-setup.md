# PRD: Workspace Setup — park monorepo

## Problem Statement

Sunny Side Technologies has a single-crate hello-world Rust project with no structure, no deployment, and no path to hosting content or shipping products. The company needs a monorepo foundation that can serve a static website today and support algo trading software tomorrow — without the two concerns bleeding into each other.

There is no way to write markdown content and see it deployed. There is no way to share types between future crates. There is no Docker image to run. There is no toolchain version management. The repo is a blank slate with only agent pipeline skills committed.

## Solution

When this work is complete:

- The repo is a Cargo workspace with a `crates/` directory following the moltis naming pattern (short directory names, `park-` prefixed package names).
- **mise** (`mise.toml` at repo root) manages all toolchain versions: Rust (via rustup), and any other tools the project depends on. Any contributor runs `mise install` and gets the exact same toolchain. No global installs, no version drift.
- `park-web` is an axum server that serves a static website. Content is authored as markdown files in `docs/src/`. At build time, a build script parses the markdown, renders it through askama templates, and embeds the HTML into the binary. The server serves these pre-rendered pages.
- `park-common` is a shared library crate holding types used across the workspace: theme config, markdown frontmatter schema, site metadata.
- A theme system driven by `crates/web/theme.toml` produces CSS custom properties (`--color-primary`, `--font-body`, etc.). Changing the theme means editing one file and rebuilding.
- A multi-stage Dockerfile builds the server binary and bundles static assets into a slim Debian runtime image. `docker compose up --build` runs the site on `:3000`, accessible via Tailscale on the host network.
- Planning artifacts (PRDs, issues, tasks) live under `docs/planning/`. Website content lives under `docs/src/`. They do not mix.
- The `skills/` directory is unchanged.

## User Stories

1. As a content author, I want to write a markdown file in `docs/src/` and have it appear as a page on the website after rebuild, so that publishing content requires no HTML knowledge.
2. As a content author, I want to use YAML frontmatter in my markdown to set page title, description, and slug, so that each page has proper metadata.
3. As a developer, I want `cargo build -p park-web` to compile all markdown content into the server binary, so that the deployed artifact is a single file with no runtime file dependencies for content.
4. As a developer, I want askama templates in `crates/web/templates/` to control page layout, so that I can change the HTML structure without touching content.
5. As a designer, I want to edit `crates/web/theme.toml` to change colors, fonts, and spacing, and have those values injected into CSS custom properties at build time, so that theming is centralized.
6. As a developer, I want `park-common` to own the frontmatter struct and theme config struct, so that future crates can reuse these types without depending on `park-web`.
7. As an operator, I want to run `docker compose -f docker/docker-compose.yml up --build` and have a working site on `0.0.0.0:3000`, so that deployment is one command.
8. As a visitor, I want to hit `/` and see the index page rendered from `docs/src/index.md`, so that the homepage works.
9. As a visitor, I want to hit `/about` and see the about page rendered from `docs/src/about.md`, so that content routing works by slug.
10. As a visitor, I want to hit a nonexistent path and get a styled 404 page, so that errors are handled gracefully.
11. As a monitoring system, I want to hit `/health` and get `ok`, so that uptime checks work.
12. As a developer, I want the workspace to compile with `cargo build` from the repo root, so that the monorepo is a proper Cargo workspace.
13. As a developer, I want to add a new crate by creating a directory under `crates/` and adding it to the workspace members list, so that the monorepo scales.
14. As a planner, I want PRDs and issues saved under `docs/planning/<feature>/`, so that planning artifacts are versioned alongside code and indexable by humans and machines.
15. As a mobile user on Tailscale, I want to access the site from my phone via the host's Tailscale IP on port 3000, so that I can preview deployments without public internet.
16. As a developer, I want the Docker image to be a slim runtime (~50MB base) with only the binary and static assets, so that images are fast to pull and deploy.
17. As a developer, I want CSS served from `/static/style.css` with theme variables applied, so that pages are styled.
18. As a content author, I want a 404 page that uses the same template and theme as content pages, so that the error experience is consistent.
19. As a new contributor, I want to clone the repo, run `mise install`, and have the correct Rust toolchain and all required tools available, so that onboarding is zero-friction.
20. As a developer, I want toolchain versions pinned in `mise.toml` at the repo root, so that all contributors and CI use identical versions with no drift.
21. As a developer, I want the Dockerfile to install toolchain versions from `mise.toml` (or pin the same versions independently), so that Docker builds match local builds.

## Implementation Decisions

- **Toolchain management**: mise (`mise.toml` at repo root). Pins Rust version (e.g. `rust = "1.86"`). Contributors run `mise install` after clone. Mise manages Rust via rustup backend. Future tools (e.g. wasm-bindgen-cli, cargo-watch) added to the same file.
- **Workspace resolver**: 3 (Rust 2024 edition)
- **Crate naming**: directory name is short (`web`, `common`), Cargo package name is prefixed (`park-web`, `park-common`). Follows moltis pattern.
- **Server framework**: axum 0.8 with tokio runtime
- **Template engine**: askama — compile-time template rendering, type-safe
- **Markdown parsing**: pulldown-cmark (standard, fast, no runtime deps)
- **Frontmatter**: YAML block delimited by `---`, parsed with serde_yaml into a struct owned by `park-common`
- **Build-time pipeline**: `build.rs` in `park-web` scans `docs/src/`, parses each `.md` file, renders through askama, writes HTML to `OUT_DIR`. The binary embeds these via `include_dir` or generated code.
- **Theme config**: TOML file at `crates/web/theme.toml`, parsed at build time, injected into a CSS template as custom properties
- **Static assets**: served from `/static/*` via tower-http `ServeDir` (or embedded if all assets are build-time generated)
- **Content routing**: slug derived from markdown filename (`about.md` → `/about`, `index.md` → `/`)
- **Docker**: multi-stage build. Stage 1: `rust:1.86-bookworm` builds `park-web`. Stage 2: `debian:bookworm-slim` runtime. Rust version in Dockerfile kept in sync with `mise.toml`.
- **Deployment**: Docker Compose on host, port 3000, Tailscale handles network access
- **Planning docs**: `docs/planning/<feature>/prd-NNN-<name>.md`, `docs/planning/<feature>/issues-NNN-<name>.md`
- **Existing `skills/` directory**: untouched, stays at repo root, not a workspace member

## Module Design

### park-web
- **Name**: park-web
- **Responsibility**: HTTP server. Serves build-time rendered HTML pages, static CSS, health endpoint.
- **Interface**: Binary. Listens on `0.0.0.0:3000`. Routes: `/` (index), `/{slug}` (content pages), `/static/*` (CSS/assets), `/health` (returns "ok"). 404 for unknown routes.
- **Tested**: Yes — health endpoint returns 200, index page contains expected content, unknown route returns 404, content pages render correctly.

### park-common
- **Name**: park-common
- **Responsibility**: Shared types. Frontmatter struct (title, description, slug), theme config struct, site metadata.
- **Interface**: Library. Exports `Frontmatter`, `ThemeConfig`, parsing functions. No IO — pure data types and parsing.
- **Tested**: Yes — frontmatter parsing from raw string, theme config deserialization from TOML, edge cases (missing fields, empty frontmatter).

### Build pipeline (build.rs in park-web)
- **Name**: build pipeline
- **Responsibility**: At compile time: scan `docs/src/`, parse frontmatter + markdown, render through askama templates with theme config, output HTML to `OUT_DIR`.
- **Interface**: `build.rs` entry point. Reads `docs/src/*.md` and `crates/web/theme.toml`. Writes rendered HTML and generated route map to `OUT_DIR`.
- **Tested**: No separate unit tests. Verified by `park-web` integration tests that assert rendered content.

### Theme system
- **Name**: theme system
- **Responsibility**: CSS custom properties generated from `crates/web/theme.toml`. Controls colors, fonts, spacing.
- **Interface**: TOML file in, CSS file out (at build time). CSS uses `var(--color-primary)`, etc. Templates reference the generated stylesheet.
- **Tested**: No — visual verification.

### Toolchain config (mise.toml)
- **Name**: toolchain config
- **Responsibility**: Pin all project tool versions. Single source of truth for Rust version and any future tools.
- **Interface**: `mise.toml` at repo root. `mise install` provisions everything. `mise exec -- cargo build` runs with correct toolchain.
- **Tested**: No — verified by `mise doctor` and successful builds.

## Testing Decisions

- Test external behavior: HTTP responses, rendered content, status codes.
- `park-common`: unit tests for frontmatter parsing and theme config deserialization.
- `park-web`: integration tests using axum's test utilities (`TestClient` or tower `ServiceExt`). Assert status codes, content-type headers, body contains expected strings.
- No snapshot tests for HTML output in v1 — too brittle during early iteration.
- Reference: standard axum test patterns from axum docs.

## Out of Scope

- Algo trading crates — not scaffolded, not planned in this PRD.
- Public internet deployment — Tailscale only for now.
- Runtime markdown rendering — all content is build-time.
- JavaScript / WASM frontend — server-rendered HTML only.
- Authentication or admin interface.
- CI/CD pipeline (GitHub Actions) — future PRD.
- SEO, sitemap, RSS — future PRD.
- Hot-reload / watch mode — rebuild-on-change is acceptable.
- Blog-specific features (tags, categories, pagination) — this is a company homepage, not blog software.

## Open Questions

None. All branches resolved during interview.

## Further Notes

- The repo currently uses Rust edition 2024 which requires resolver 3 in workspace manifest.
- `park-web` embeds content at compile time, meaning the Docker image needs no volume mounts for content. Content changes require rebuild + redeploy.
- Tailscale is pre-configured on the host. Docker Compose uses `network_mode: host` or exposes port 3000 — either works since Tailscale runs at the host level.
- The `skills/` directory contains the agent pipeline (write-a-prd, prd-to-issues, issue-to-tasks, code-review, final-audit) and should remain at repo root as plain files.
- mise is the single entry point for toolchain setup. The README should document `mise install` as the first step after clone.
