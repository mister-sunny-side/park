# Issues for PRD-001: Workspace Setup — park monorepo

Parent PRD: `docs/planning/monorepo/prd-001-workspace-setup.md`

---

## Issue 1: Workspace scaffold + mise toolchain

**Type**: AFK
**Blocked by**: None — can start immediately

### Parent PRD

`docs/planning/monorepo/prd-001-workspace-setup.md`

### What to build

Convert the single-crate repo into a Cargo workspace. Replace the root `Cargo.toml` package definition with a workspace manifest using resolver 3. Create `crates/web/` and `crates/common/` with minimal `Cargo.toml` files that compile (empty `main.rs` for web, empty `lib.rs` for common). Add `mise.toml` at repo root pinning Rust to 1.86. Update `.gitignore` for workspace layout. Update `README.md` with setup instructions (`mise install` → `cargo build`). Delete the old `src/main.rs`.

### How to verify

- **Manual**: `mise install` provisions Rust 1.86. `cargo build` from repo root succeeds. `cargo build -p park-web` and `cargo build -p park-common` succeed independently.
- **Automated**: `cargo check --workspace` exits 0.

### Acceptance criteria

- [ ] Root `Cargo.toml` is a workspace manifest with `resolver = "3"` and members `["crates/web", "crates/common"]`
- [ ] `crates/web/Cargo.toml` defines package `park-web` with `version.workspace = true` and `edition.workspace = true`
- [ ] `crates/common/Cargo.toml` defines package `park-common` with `version.workspace = true` and `edition.workspace = true`
- [ ] `mise.toml` at repo root pins `rust = "1.86"`
- [ ] `mise install` provisions the correct Rust version
- [ ] `cargo build --workspace` succeeds from repo root
- [ ] Old `src/main.rs` is removed
- [ ] `skills/` directory is unchanged
- [ ] `README.md` documents `mise install` as first setup step

### User stories addressed

- User story 12: Workspace compiles with `cargo build` from repo root
- User story 13: New crates addable via `crates/` directory
- User story 19: Clone + `mise install` → toolchain ready
- User story 20: Toolchain versions pinned in `mise.toml`

---

## Issue 2: park-common — frontmatter + theme config types

**Type**: AFK
**Blocked by**: Issue 1

### Parent PRD

`docs/planning/monorepo/prd-001-workspace-setup.md`

### What to build

Implement the shared types in `park-common`. Define a `Frontmatter` struct (title, description, slug — all `String`, slug optional/derived from filename). Define a `ThemeConfig` struct (colors, fonts, spacing as string fields). Implement `Frontmatter::parse(raw: &str) -> Result<(Frontmatter, String)>` that splits YAML frontmatter from markdown body. Implement `ThemeConfig` deserialization from TOML via serde. Add unit tests for both.

Dependencies: `serde`, `serde_yaml`, `toml`.

### How to verify

- **Automated**: `cargo test -p park-common` — all tests pass. Tests cover: valid frontmatter parsing, missing optional fields, empty frontmatter, malformed YAML returns error, valid theme TOML deserialization, missing theme fields return error.

### Acceptance criteria

- [ ] `Frontmatter` struct with `title: String`, `description: String`, `slug: Option<String>`
- [ ] `Frontmatter::parse()` splits `---` delimited YAML from markdown body
- [ ] Given valid frontmatter, parse returns struct + body string
- [ ] Given missing `---` delimiters, parse returns error
- [ ] Given empty optional fields, parse succeeds with defaults
- [ ] `ThemeConfig` struct with color, font, and spacing fields
- [ ] `ThemeConfig` deserializes from TOML string
- [ ] Given missing required theme fields, deserialization returns error
- [ ] All types derive `Debug`, `Clone`, `serde::Deserialize`
- [ ] `cargo test -p park-common` passes

### User stories addressed

- User story 2: YAML frontmatter for page metadata
- User story 5: Theme config struct
- User story 6: Shared types in park-common

---

## Issue 3: Build pipeline — markdown to HTML via askama

**Type**: AFK
**Blocked by**: Issue 2

### Parent PRD

`docs/planning/monorepo/prd-001-workspace-setup.md`

### What to build

Create `build.rs` in `crates/web/` that implements the compile-time content pipeline. The build script: scans `docs/src/*.md`, uses `park-common::Frontmatter::parse()` to extract metadata and body, converts markdown body to HTML via `pulldown-cmark`, renders through an askama `page.html` template, writes each rendered page to `OUT_DIR`. Generate a route map (slug → filename) as a Rust source file in `OUT_DIR` that the server can `include!()`. Create askama templates in `crates/web/templates/`: `base.html` (HTML shell with `<head>`, theme CSS link, `{% block content %}`) and `page.html` (extends base, renders title + HTML body). Add seed content: `docs/src/index.md` and `docs/src/about.md` with frontmatter.

Build dependencies: `pulldown-cmark`, `askama`, `park-common`, `toml`.

### How to verify

- **Manual**: `cargo build -p park-web` succeeds. Inspect `OUT_DIR` for rendered HTML files. HTML contains expected content from seed markdown.
- **Automated**: Verified via Issue 4 integration tests (server serves correct content).

### Acceptance criteria

- [ ] `build.rs` scans `docs/src/*.md` and processes each file
- [ ] Frontmatter is parsed via `park-common::Frontmatter::parse()`
- [ ] Markdown body is converted to HTML via `pulldown-cmark`
- [ ] HTML is rendered through askama `page.html` template
- [ ] Route map is generated as includeable Rust source in `OUT_DIR`
- [ ] `docs/src/index.md` exists with title "Sunny Side Technologies" and content
- [ ] `docs/src/about.md` exists with title "About" and content
- [ ] `cargo build -p park-web` succeeds and produces rendered HTML in `OUT_DIR`
- [ ] `build.rs` sets `cargo::rerun-if-changed` for `docs/src/` and templates

### User stories addressed

- User story 1: Markdown in `docs/src/` becomes a page after rebuild
- User story 3: Content compiled into server binary
- User story 4: Askama templates control layout
- User story 8: Index page rendered from `index.md`
- User story 9: About page rendered from `about.md`

---

## Issue 4: park-web — axum server + content routing

**Type**: AFK
**Blocked by**: Issue 3

### Parent PRD

`docs/planning/monorepo/prd-001-workspace-setup.md`

### What to build

Implement the axum HTTP server in `crates/web/src/main.rs`. The server includes the generated route map and rendered HTML from the build pipeline. Routes: `GET /` serves the index page, `GET /{slug}` serves content pages by slug lookup, `GET /health` returns plain text "ok", `GET /static/*` serves static assets (CSS) via tower-http `ServeDir` or embedded assets. Unknown routes return 404 (plain text for now — styled 404 is Issue 8). Add integration tests using axum's `TestClient` / tower `ServiceExt` that verify status codes and response bodies.

Dependencies: `axum`, `tokio`, `tower-http`, `tracing`, `tracing-subscriber`.

### How to verify

- **Manual**: `cargo run -p park-web` starts server on `:3000`. `curl localhost:3000/` returns HTML with homepage content. `curl localhost:3000/about` returns about page. `curl localhost:3000/health` returns "ok". `curl localhost:3000/nonexistent` returns 404.
- **Automated**: `cargo test -p park-web` — integration tests assert all routes.

### Acceptance criteria

- [ ] Server binds to `0.0.0.0:3000`
- [ ] `GET /` returns 200 with HTML containing homepage content
- [ ] `GET /about` returns 200 with HTML containing about page content
- [ ] `GET /health` returns 200 with body "ok"
- [ ] `GET /static/style.css` returns 200 with CSS content
- [ ] `GET /nonexistent` returns 404
- [ ] Integration tests verify all route behaviors
- [ ] `cargo test -p park-web` passes
- [ ] Server logs startup message via `tracing`

### User stories addressed

- User story 8: Homepage served from index.md
- User story 9: Content routing by slug
- User story 10: 404 for unknown routes (unstyled — styled in Issue 8)
- User story 11: Health endpoint
- User story 17: CSS served from `/static/style.css`

---

## Issue 5: Theme system — theme.toml to CSS custom properties

**Type**: AFK
**Blocked by**: Issue 2

### Parent PRD

`docs/planning/monorepo/prd-001-workspace-setup.md`

### What to build

Create `crates/web/theme.toml` with default theme values: primary color, background color, text color, accent color, font-body, font-heading, spacing-unit. Extend `build.rs` to read `theme.toml`, deserialize via `park-common::ThemeConfig`, and generate a `style.css` file in `OUT_DIR` that defines CSS custom properties (`:root { --color-primary: #xxx; ... }`). Include base styles using these variables (body font, heading styles, max-width container, basic reset). The generated CSS is served by the server at `/static/style.css`. The askama `base.html` template links to this stylesheet.

### How to verify

- **Manual**: `cargo build -p park-web`. Inspect generated `style.css` in `OUT_DIR`. CSS contains `:root` block with custom properties matching `theme.toml` values. Change a color in `theme.toml`, rebuild, verify CSS changes.
- **Automated**: Verified via Issue 4 integration test (`GET /static/style.css` returns 200 with CSS).

### Acceptance criteria

- [ ] `crates/web/theme.toml` exists with default color, font, and spacing values
- [ ] `build.rs` reads and deserializes `theme.toml` via `ThemeConfig`
- [ ] `build.rs` generates `style.css` with `:root { --color-primary: ...; }` block
- [ ] CSS includes base styles using `var(--color-primary)` etc.
- [ ] `base.html` template includes `<link rel="stylesheet" href="/static/style.css">`
- [ ] Changing `theme.toml` and rebuilding produces updated CSS
- [ ] `build.rs` sets `cargo::rerun-if-changed` for `theme.toml`

### User stories addressed

- User story 5: Edit theme.toml to change colors/fonts/spacing
- User story 17: CSS served with theme variables

---

## Issue 6: Docker — multi-stage build + compose

**Type**: AFK
**Blocked by**: Issue 4, Issue 5

### Parent PRD

`docs/planning/monorepo/prd-001-workspace-setup.md`

### What to build

Create `docker/Dockerfile` with a multi-stage build. Stage 1 (`build`): use `rust:1.86-bookworm`, copy workspace, build `park-web` in release mode. Stage 2 (`runtime`): use `debian:bookworm-slim`, install `ca-certificates`, copy the `park-web` binary and any static assets from the build stage. Expose port 3000, set `RUST_LOG=info`, run the binary. Create `docker/docker-compose.yml` that builds from the repo root using the Dockerfile, maps port `3000:3000`, sets restart policy. The Rust version in the Dockerfile must match `mise.toml`.

### How to verify

- **Manual**: `docker compose -f docker/docker-compose.yml up --build`. Container starts, logs show "park-web listening on 0.0.0.0:3000". `curl localhost:3000/` returns homepage. `curl localhost:3000/health` returns "ok". Access via Tailscale IP from phone.
- **Automated**: Verified via Issue 9 (E2E tests against running container).

### Acceptance criteria

- [ ] `docker/Dockerfile` exists with multi-stage build (build + runtime)
- [ ] Build stage uses `rust:1.86-bookworm` (matches `mise.toml`)
- [ ] Runtime stage uses `debian:bookworm-slim`
- [ ] Runtime image contains only the binary, static assets, and `ca-certificates`
- [ ] `docker/docker-compose.yml` exists with port 3000 mapping
- [ ] `docker compose up --build` produces a running container serving the site
- [ ] Container is accessible on `0.0.0.0:3000`
- [ ] Container is accessible via host Tailscale IP on port 3000

### User stories addressed

- User story 7: One-command deployment via docker compose
- User story 15: Accessible via Tailscale
- User story 16: Slim runtime image
- User story 21: Docker build matches mise.toml toolchain version

---

## Issue 7: Docs structure + planning artifact layout

**Type**: AFK
**Blocked by**: Issue 1

### Parent PRD

`docs/planning/monorepo/prd-001-workspace-setup.md`

### What to build

Create the `docs/` directory structure. `docs/src/` holds website content markdown (created in Issue 3 with seed files). `docs/planning/` holds planning artifacts. Move this PRD and issues file into `docs/planning/monorepo/`. Add a `docs/README.md` explaining the directory structure: `src/` for website content, `planning/` for PRDs/issues/tasks. Ensure `docs/planning/` files are NOT processed by the build pipeline (build.rs only scans `docs/src/`).

### How to verify

- **Manual**: Directory structure exists. `docs/README.md` explains layout. `cargo build -p park-web` does not attempt to render planning docs.
- **Automated**: Build succeeds without processing planning docs.

### Acceptance criteria

- [ ] `docs/src/` exists for website content
- [ ] `docs/planning/monorepo/` exists with PRD and issues files
- [ ] `docs/README.md` documents the directory structure
- [ ] Build pipeline only processes `docs/src/*.md`, ignores `docs/planning/`
- [ ] Planning artifacts are committed and versioned

### User stories addressed

- User story 14: Planning artifacts under `docs/planning/`

---

## Issue 8: 404 page + error handling

**Type**: AFK
**Blocked by**: Issue 4, Issue 5

### Parent PRD

`docs/planning/monorepo/prd-001-workspace-setup.md`

### What to build

Create a styled 404 page using the same askama template system and theme as content pages. Add a `404.html` template (or a dedicated askama template) that extends `base.html`, shows a "Page not found" message with consistent styling. Update the axum fallback handler to serve this rendered 404 page with status code 404. The 404 page should use the same CSS custom properties and layout as content pages.

### How to verify

- **Manual**: `curl -s -o /dev/null -w "%{http_code}" localhost:3000/nonexistent` returns 404. The response body contains styled HTML with the same theme as other pages.
- **Automated**: Integration test asserts 404 status code and body contains expected error markup.

### Acceptance criteria

- [ ] 404 template exists, extends `base.html`, uses theme CSS
- [ ] Unknown routes return HTTP 404 with the styled 404 page
- [ ] 404 page contains "Page not found" or equivalent message
- [ ] 404 page uses same layout and theme as content pages
- [ ] Integration test verifies 404 status and styled content

### User stories addressed

- User story 10: Styled 404 for unknown routes
- User story 18: 404 uses same template and theme as content pages

---

## Issue 9: park-e2e — playwright-rs integration tests

**Type**: AFK
**Blocked by**: Issue 6, Issue 8

### Parent PRD

`docs/planning/monorepo/prd-001-workspace-setup.md`

### What to build

Create `crates/e2e/` with package name `park-e2e`. This is a test-only crate (no `src/main.rs` or `src/lib.rs` needed — tests live in `tests/`). Depends on `playwright-rs` and `tokio`. The tests launch a headless browser via playwright, connect to the running park-web container (default `http://localhost:3000`), and verify the full rendered output end-to-end. Test cases: homepage loads and contains expected heading, about page loads and contains expected content, health endpoint returns "ok", nonexistent route shows styled 404 page, CSS is loaded and theme variables are applied (check computed styles or stylesheet content). The target URL should be configurable via environment variable (`PARK_BASE_URL`) for flexibility. Add `playwright-rs` to `mise.toml` if it needs a Node.js runtime for the Playwright driver. Document how to run: start the container, then `cargo test -p park-e2e`.

### How to verify

- **Manual**: Start container via `docker compose up --build`. Run `cargo test -p park-e2e`. All tests pass. Stop container. Run tests again — they fail (proving they actually hit the server).
- **Automated**: `cargo test -p park-e2e` with running container exits 0.

### Acceptance criteria

- [ ] `crates/e2e/Cargo.toml` defines package `park-e2e` with `playwright-rs` and `tokio` dependencies
- [ ] Tests are in `crates/e2e/tests/` directory
- [ ] `PARK_BASE_URL` env var configures target (default `http://localhost:3000`)
- [ ] Test: homepage loads, page title is correct, heading contains expected text
- [ ] Test: about page loads, contains expected content
- [ ] Test: `/health` returns "ok"
- [ ] Test: nonexistent route returns styled 404 page
- [ ] Test: CSS stylesheet is loaded and contains theme custom properties
- [ ] All tests pass against running container
- [ ] All tests fail gracefully when no container is running (connection refused, not panic)
- [ ] `README.md` documents how to run E2E tests

### User stories addressed

- User story 8: Homepage renders correctly (verified in browser)
- User story 9: Content routing works (verified in browser)
- User story 10: 404 page renders correctly (verified in browser)
- User story 11: Health endpoint works
- User story 15: Accessible deployment (tests prove it)

---
