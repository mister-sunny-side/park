# Tasks for Issues-001: Workspace Setup — park monorepo

Parent issues: `docs/planning/monorepo/issues-001-workspace-setup.md`
Parent PRD: `docs/planning/monorepo/prd-001-workspace-setup.md`

---

## Issue 1: Workspace scaffold + mise toolchain

### 1.1. Create `mise.toml` with Rust 1.86

**Type**: CONFIG
**Output**: `mise install` provisions Rust 1.86
**Depends on**: none

Create `mise.toml` at the repo root. Pin `rust = "1.86"` under `[tools]`. Run `mise install` to verify it provisions the correct Rust version. This is the single source of truth for toolchain versions.

---

### 1.2. Replace root `Cargo.toml` with workspace manifest

**Type**: WRITE
**Output**: Workspace `Cargo.toml` exists with resolver 3 and workspace members
**Depends on**: none

Replace the existing root `Cargo.toml` (which defines a single `park` package) with a workspace manifest. Set `resolver = "3"`, `members = ["crates/web", "crates/common"]`. Define `[workspace.package]` with `version = "0.1.0"`, `edition = "2024"`, `license = "MIT"`, `repository = "https://github.com/mister-sunny-side/park"`. Do not add dependencies yet — just the workspace shell.

---

### 1.3. Scaffold `crates/common/` with empty lib

**Type**: WRITE
**Output**: `cargo build -p park-common` exits 0
**Depends on**: 1.2

Create `crates/common/Cargo.toml` defining package `park-common` with `version.workspace = true` and `edition.workspace = true`. Create `crates/common/src/lib.rs` with an empty module (just a comment). Verify `cargo build -p park-common` succeeds.

---

### 1.4. Scaffold `crates/web/` with empty main

**Type**: WRITE
**Output**: `cargo build -p park-web` exits 0
**Depends on**: 1.2

Create `crates/web/Cargo.toml` defining package `park-web` with `version.workspace = true` and `edition.workspace = true`. Create `crates/web/src/main.rs` with an empty `fn main() {}`. Verify `cargo build -p park-web` succeeds.

---

### 1.5. Remove old `src/main.rs`, update `.gitignore`

**Type**: WRITE
**Output**: No `src/` directory at repo root, `.gitignore` covers workspace layout
**Depends on**: 1.3, 1.4

Delete the old `src/main.rs` and `src/` directory. Update `.gitignore` to include `/target` and `/crates/*/target`. Verify `cargo build --workspace` still succeeds.

---

### 1.6. Update `README.md` with setup instructions

**Type**: WRITE
**Output**: README documents clone → `mise install` → `cargo build` workflow
**Depends on**: 1.1, 1.5

Rewrite `README.md` with: project name and description ("Sunny Side Technologies — Rust monorepo"), quick start section documenting `mise install` then `cargo build`, workspace structure overview listing `crates/web` and `crates/common` with one-line descriptions, and a note that `skills/` contains agent pipeline definitions.

---

## Issue 2: park-common — frontmatter + theme config types

### 2.1. Add serde, serde_yaml, toml deps to park-common

**Type**: CONFIG
**Output**: `Cargo.toml` updated, `cargo check -p park-common` exits 0
**Depends on**: none

Add `serde = { version = "1", features = ["derive"] }`, `serde_yaml = "0.9"`, and `toml = "0.8"` as dependencies in `crates/common/Cargo.toml`. Run `cargo check -p park-common` to verify resolution.

---

### 2.2. Implement `Frontmatter` struct + parse function

**Type**: WRITE
**Output**: `Frontmatter::parse()` compiles
**Depends on**: 2.1

In `crates/common/src/lib.rs` (or a `frontmatter.rs` module), define `Frontmatter` with fields: `title: String`, `description: String`, `slug: Option<String>`. Derive `Debug`, `Clone`, `serde::Deserialize`. Implement `Frontmatter::parse(raw: &str) -> Result<(Frontmatter, String), Error>` that finds the first `---` delimiter pair, deserializes the YAML between them into `Frontmatter`, and returns the remaining string as the markdown body. Define an appropriate error type.

---

### 2.3. Unit tests for `Frontmatter::parse()`

**Type**: TEST
**Output**: `cargo test -p park-common` — frontmatter tests pass
**Depends on**: 2.2

Write unit tests in `crates/common/src/` (inline `#[cfg(test)]` module). Test cases: valid frontmatter with all fields, valid frontmatter with missing optional slug, empty body after frontmatter, no `---` delimiters returns error, malformed YAML returns error, only opening `---` returns error.

---

### 2.4. Implement `ThemeConfig` struct + TOML deserialization

**Type**: WRITE
**Output**: `ThemeConfig` deserializes from TOML string
**Depends on**: 2.1

In `crates/common/src/` (a `theme.rs` module), define `ThemeConfig` with fields for colors (`color_primary`, `color_bg`, `color_text`, `color_accent`), fonts (`font_body`, `font_heading`), and spacing (`spacing_unit`). All `String` type. Derive `Debug`, `Clone`, `serde::Deserialize`. Implement `ThemeConfig::from_toml(raw: &str) -> Result<ThemeConfig, Error>` using `toml::from_str`.

---

### 2.5. Unit tests for `ThemeConfig`

**Type**: TEST
**Output**: `cargo test -p park-common` — all tests pass
**Depends on**: 2.4

Write unit tests for `ThemeConfig::from_toml()`. Test cases: valid TOML with all fields, missing required field returns error, extra unknown fields are ignored. Verify all fields round-trip correctly.

---

## Issue 3: Build pipeline — markdown to HTML via askama

### 3.1. Add build deps to park-web

**Type**: CONFIG
**Output**: `Cargo.toml` updated with build-dependencies
**Depends on**: none

Add `[build-dependencies]` to `crates/web/Cargo.toml`: `pulldown-cmark = "0.12"`, `askama = "0.13"`, `park-common = { path = "../common" }`, `toml = "0.8"`. Also add `askama = "0.13"` to regular `[dependencies]` since templates are used at runtime for 404 (Issue 8). Run `cargo check -p park-web` to verify.

---

### 3.2. Create askama templates: `base.html` + `page.html`

**Type**: WRITE
**Output**: Template files in `crates/web/templates/`
**Depends on**: none

Create `crates/web/templates/base.html`: HTML5 shell with `<meta charset>`, `<meta viewport>`, `<title>{% block title %}{% endblock %}</title>`, `<link rel="stylesheet" href="/static/style.css">`, `<body>` with a `<main>{% block content %}{% endblock %}</main>`. Create `crates/web/templates/page.html`: extends `base.html`, fills `title` block with page title, fills `content` block with rendered HTML body.

---

### 3.3. Create seed content: `docs/src/index.md` + `docs/src/about.md`

**Type**: WRITE
**Output**: Markdown files with YAML frontmatter in `docs/src/`
**Depends on**: none

Create `docs/src/index.md` with frontmatter `title: "Sunny Side Technologies"`, `description: "AI systems that create peace, prosperity, and love"`. Body: a heading and short intro paragraph. Create `docs/src/about.md` with frontmatter `title: "About"`, `description: "About Sunny Side Technologies"`. Body: a heading and description paragraph. Both files use `---` YAML delimiters.

---

### 3.4. Implement `build.rs` — scan, parse, render, write HTML to OUT_DIR

**Type**: WRITE
**Output**: `cargo build -p park-web` produces rendered HTML in OUT_DIR
**Depends on**: 3.1, 3.2, 3.3

Create `crates/web/build.rs`. The build script: reads all `*.md` files from `../../docs/src/` (relative to crate root), parses each with `park_common::Frontmatter::parse()`, converts markdown body to HTML with `pulldown_cmark`, renders through the `page.html` askama template (pass title and HTML body as template variables), writes each rendered HTML file to `OUT_DIR` named by slug (derived from filename if `slug` is None in frontmatter). Set `cargo::rerun-if-changed` for `docs/src/` directory and `crates/web/templates/`.

---

### 3.5. Generate route map as includeable Rust source in OUT_DIR

**Type**: WRITE
**Output**: `build.rs` outputs route map, `main.rs` can `include!()` it
**Depends on**: 3.4

Extend `build.rs` to generate a Rust source file in `OUT_DIR` (e.g. `routes.rs`) that defines a function or static data structure mapping slug strings to rendered HTML strings (using `include_str!` pointing to the generated HTML files). The server's `main.rs` will `include!()` this file to get the route map at compile time.

---

## Issue 4: park-web — axum server + content routing

### 4.1. Add axum, tokio, tower-http, tracing deps to park-web

**Type**: CONFIG
**Output**: `Cargo.toml` updated with runtime dependencies
**Depends on**: none

Add to `crates/web/Cargo.toml` `[dependencies]`: `axum = "0.8"`, `tokio = { version = "1", features = ["full"] }`, `tower-http = { version = "0.6", features = ["fs"] }`, `tracing = "0.1"`, `tracing-subscriber = "0.3"`. Run `cargo check -p park-web`.

---

### 4.2. Implement server: routes for `/`, `/{slug}`, `/health`, `/static/*`

**Type**: WRITE
**Output**: `cargo run -p park-web` serves pages on :3000
**Depends on**: 4.1

Implement `crates/web/src/main.rs`. Initialize tracing. Build axum `Router` with: `GET /` serving the index page HTML from the included route map, `GET /:slug` looking up slug in route map and returning HTML or 404, `GET /health` returning plain text "ok", `nest_service("/static", ...)` serving generated CSS and any static assets from embedded data or a ServeDir. Bind to `0.0.0.0:3000`. Use `include!()` to pull in the generated route map from `build.rs`.

---

### 4.3. Integration tests for all routes

**Type**: TEST
**Output**: `cargo test -p park-web` passes
**Depends on**: 4.2

Add `[dev-dependencies]` for axum test utilities (e.g. `tower = { version = "0.5", features = ["util"] }`, `hyper = "1"`). Write integration tests in `crates/web/tests/` or inline. Tests: `GET /` returns 200 with HTML containing "Sunny Side Technologies", `GET /about` returns 200 with HTML containing "About", `GET /health` returns 200 with body "ok", `GET /nonexistent` returns 404.

---

## Issue 5: Theme system — theme.toml to CSS custom properties

### 5.1. Create `crates/web/theme.toml` with default values

**Type**: CONFIG
**Output**: TOML file with colors, fonts, spacing
**Depends on**: none

Create `crates/web/theme.toml` with sensible defaults: `color_primary`, `color_bg`, `color_text`, `color_accent` as hex strings, `font_body` and `font_heading` as font-family strings (system font stack), `spacing_unit` as a CSS value (e.g. "1rem"). Fields must match `park_common::ThemeConfig` struct.

---

### 5.2. Extend `build.rs` to generate `style.css` from theme.toml

**Type**: WRITE
**Output**: CSS with `:root` custom properties in OUT_DIR
**Depends on**: 5.1

Extend `crates/web/build.rs` to read `theme.toml`, deserialize via `park_common::ThemeConfig`, and write a `style.css` file to `OUT_DIR`. The CSS should define `:root { --color-primary: ...; --color-bg: ...; --color-text: ...; --color-accent: ...; --font-body: ...; --font-heading: ...; --spacing-unit: ...; }` followed by base styles using these variables (body background/color/font, heading font, max-width container, basic reset). Set `cargo::rerun-if-changed` for `theme.toml`.

---

### 5.3. Update `base.html` to link generated stylesheet

**Type**: WRITE
**Output**: Template includes `<link>` to `/static/style.css`
**Depends on**: 5.2

Ensure `crates/web/templates/base.html` has `<link rel="stylesheet" href="/static/style.css">` in the `<head>`. This may already be done in task 3.2 — if so, verify it and ensure the server route for `/static/style.css` serves the generated CSS from the build step.

---

## Issue 6: Docker — multi-stage build + compose

### 6.1. Create `docker/Dockerfile` with multi-stage build

**Type**: CONFIG
**Output**: Dockerfile builds park-web binary into slim runtime image
**Depends on**: none

Create `docker/Dockerfile`. Stage 1 (`build`): `FROM rust:1.86-bookworm`, `WORKDIR /build`, copy `Cargo.toml`, `Cargo.lock`, `crates/`, and `docs/src/` into the build context, run `cargo build --release -p park-web`. Stage 2 (`runtime`): `FROM debian:bookworm-slim`, install `ca-certificates`, copy `park-web` binary from build stage, copy generated static assets (CSS) from build stage's OUT_DIR, expose 3000, set `RUST_LOG=info`, `CMD ["/app/park-web"]`.

---

### 6.2. Create `docker/docker-compose.yml`

**Type**: CONFIG
**Output**: `docker compose up --build` runs container on :3000
**Depends on**: 6.1

Create `docker/docker-compose.yml`. Service `park`: build context is `..` (repo root), dockerfile is `docker/Dockerfile`, ports `3000:3000`, environment `RUST_LOG=info`, restart `unless-stopped`.

---

### 6.3. Verify Tailscale accessibility

**Type**: TEST
**Output**: Site reachable from Tailscale IP on phone
**Depends on**: 6.2

Run `docker compose -f docker/docker-compose.yml up --build`. Confirm container starts and logs show listening on :3000. Confirm `curl localhost:3000/health` returns "ok". Confirm site is reachable at the host's Tailscale IP on port 3000. This is a manual verification step — document the Tailscale IP used.

---

## Issue 7: Docs structure + planning artifact layout

### 7.1. Create `docs/` directory structure + README

**Type**: WRITE
**Output**: `docs/src/`, `docs/planning/monorepo/`, `docs/README.md` exist
**Depends on**: none

Create `docs/README.md` documenting the directory layout: `src/` contains website content as markdown files (rendered to HTML at build time), `planning/` contains PRDs, issues, and task files organized by feature. Note that only `docs/src/` is processed by the build pipeline.

---

### 7.2. Commit PRD, issues, and task files into `docs/planning/monorepo/`

**Type**: WRITE
**Output**: Planning artifacts committed in correct location
**Depends on**: 7.1

Ensure `docs/planning/monorepo/prd-001-workspace-setup.md`, `docs/planning/monorepo/issues-001-workspace-setup.md`, and `docs/planning/monorepo/tasks-001-workspace-setup.md` (this file) are committed in the repo. These are the planning artifacts for this work.

---

## Issue 8: 404 page + error handling

### 8.1. Create `404.html` askama template extending `base.html`

**Type**: WRITE
**Output**: Template file in `crates/web/templates/`
**Depends on**: none

Create `crates/web/templates/404.html` that extends `base.html`. The `title` block should contain "Page not found". The `content` block should contain a heading "Page not found" and a short message with a link back to `/`. Uses the same theme CSS as all other pages.

---

### 8.2. Render 404 template at build time via `build.rs`

**Type**: WRITE
**Output**: Rendered 404 HTML in OUT_DIR
**Depends on**: 8.1

Extend `build.rs` to render the `404.html` template at build time (with a static title and empty body, or a predefined error message). Write the rendered HTML to `OUT_DIR` as `404.html`. Include it in the binary alongside content pages.

---

### 8.3. Update axum fallback to serve styled 404 with status 404

**Type**: WRITE
**Output**: `curl localhost:3000/nonexistent` returns styled 404
**Depends on**: 8.2

Update the axum router's fallback handler to return the pre-rendered 404 HTML with HTTP status 404 and content-type `text/html`. Replace the plain-text 404 from Issue 4 with this styled version.

---

### 8.4. Integration test for styled 404

**Type**: TEST
**Output**: Test asserts 404 status + styled HTML body
**Depends on**: 8.3

Add or update the integration test for unknown routes. Assert that the response has status 404, content-type `text/html`, and body contains "Page not found" and the theme stylesheet link.

---

## Issue 9: park-e2e — playwright-rs integration tests

### 9.1. Scaffold `crates/e2e/` with playwright-rs + tokio deps

**Type**: CONFIG
**Output**: `Cargo.toml` exists, workspace member added
**Depends on**: none

Create `crates/e2e/Cargo.toml` defining package `park-e2e` with `version.workspace = true`, `edition.workspace = true`. Add dependencies: `playwright-rs = "0.1"`, `tokio = { version = "1", features = ["full"] }`. This crate has no `src/lib.rs` or `src/main.rs` — tests only. Create `crates/e2e/tests/` directory. Add `"crates/e2e"` to workspace members in root `Cargo.toml`. If playwright-rs needs Node.js for the driver, add `node` to `mise.toml`.

---

### 9.2. Implement homepage E2E test

**Type**: TEST
**Output**: Test launches browser, navigates to `/`, asserts heading
**Depends on**: 9.1

Create `crates/e2e/tests/site.rs`. Read `PARK_BASE_URL` from env (default `http://localhost:3000`). Initialize playwright, launch headless chromium. Test: navigate to base URL, assert page title contains "Sunny Side Technologies", assert an `h1` element exists with expected text.

---

### 9.3. Implement about page E2E test

**Type**: TEST
**Output**: Test navigates to `/about`, asserts content
**Depends on**: 9.1

In the same test file, add a test: navigate to `{base_url}/about`, assert page title contains "About", assert page body contains expected about content.

---

### 9.4. Implement health endpoint E2E test

**Type**: TEST
**Output**: Test hits `/health`, asserts "ok"
**Depends on**: 9.1

Add a test: navigate to `{base_url}/health`, assert body text is "ok". This can use playwright's page content or a simpler HTTP client since it's plain text.

---

### 9.5. Implement 404 E2E test

**Type**: TEST
**Output**: Test navigates to nonexistent path, asserts styled 404
**Depends on**: 9.1

Add a test: navigate to `{base_url}/this-page-does-not-exist`, assert page contains "Page not found" heading, assert the page is styled (stylesheet is loaded, page uses the themed layout).

---

### 9.6. Implement CSS theme verification test

**Type**: TEST
**Output**: Test checks stylesheet loaded with custom properties
**Depends on**: 9.1

Add a test: navigate to base URL, verify that `/static/style.css` is loaded (check network response or fetch it directly), assert CSS content contains `--color-primary` and other expected custom properties.

---

### 9.7. Add `PARK_BASE_URL` env var support + document in README

**Type**: WRITE
**Output**: Tests configurable, README documents E2E workflow
**Depends on**: 9.2, 9.3, 9.4, 9.5, 9.6

Ensure all tests read `PARK_BASE_URL` consistently (helper function). Update `README.md` to document the E2E test workflow: start container with `docker compose up --build`, run `cargo test -p park-e2e`, expected output. Document that `PARK_BASE_URL` can override the default target.

---
