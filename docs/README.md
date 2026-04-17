# docs/

## Structure

- **`src/`** — Website content as markdown files. Rendered to HTML at build time by `park-web`. Add a `.md` file here and rebuild to publish a new page.

- **`planning/`** — Planning artifacts (PRDs, issues, tasks) organized by feature. These are NOT rendered to the website. They are versioned alongside code for traceability.

### Example

```
docs/
├── src/
│   ├── index.md          → serves at /
│   └── about.md          → serves at /about
└── planning/
    └── monorepo/
        ├── prd-001-workspace-setup.md
        ├── issues-001-workspace-setup.md
        ��── tasks-001-workspace-setup.md
```
