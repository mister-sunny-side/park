use park_common::{Frontmatter, ThemeConfig};
use pulldown_cmark::{Options, Parser, html};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

fn main() {
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let workspace_root = Path::new(&manifest_dir).parent().unwrap().parent().unwrap();

    let docs_src = workspace_root.join("docs").join("src");
    let theme_path = Path::new(&manifest_dir).join("theme.toml");

    // Rerun triggers
    println!("cargo::rerun-if-changed={}", docs_src.display());
    println!("cargo::rerun-if-changed={}", theme_path.display());
    println!(
        "cargo::rerun-if-changed={}",
        Path::new(&manifest_dir).join("templates").display()
    );

    // --- Generate CSS from theme.toml ---
    let theme_raw = fs::read_to_string(&theme_path).expect("failed to read theme.toml");
    let theme: ThemeConfig = ThemeConfig::from_toml(&theme_raw).expect("invalid theme.toml");

    let css = format!(
        r#":root {{
    --color-primary: {primary};
    --color-bg: {bg};
    --color-text: {text};
    --color-accent: {accent};
    --font-body: {font_body};
    --font-heading: {font_heading};
    --spacing-unit: {spacing};
}}

*, *::before, *::after {{
    box-sizing: border-box;
    margin: 0;
    padding: 0;
}}

body {{
    font-family: var(--font-body);
    color: var(--color-text);
    background-color: var(--color-bg);
    line-height: 1.6;
}}

.container {{
    max-width: 48rem;
    margin: 0 auto;
    padding: calc(var(--spacing-unit) * 2);
}}

h1, h2, h3, h4, h5, h6 {{
    font-family: var(--font-heading);
    margin-bottom: var(--spacing-unit);
    line-height: 1.2;
}}

h1 {{ font-size: 2.5rem; color: var(--color-primary); }}
h2 {{ font-size: 2rem; }}
h3 {{ font-size: 1.5rem; }}

p {{
    margin-bottom: var(--spacing-unit);
}}

a {{
    color: var(--color-primary);
    text-decoration: none;
}}

a:hover {{
    color: var(--color-accent);
    text-decoration: underline;
}}
"#,
        primary = theme.color_primary,
        bg = theme.color_bg,
        text = theme.color_text,
        accent = theme.color_accent,
        font_body = theme.font_body,
        font_heading = theme.font_heading,
        spacing = theme.spacing_unit,
    );

    let css_path = Path::new(&out_dir).join("style.css");
    fs::write(&css_path, &css).expect("failed to write style.css");

    // --- Read base and page templates as strings ---
    let templates_dir = Path::new(&manifest_dir).join("templates");
    let base_tpl = fs::read_to_string(templates_dir.join("base.html"))
        .expect("failed to read base.html");
    let page_tpl = fs::read_to_string(templates_dir.join("page.html"))
        .expect("failed to read page.html");
    let four04_tpl = fs::read_to_string(templates_dir.join("404.html"))
        .expect("failed to read 404.html");

    // --- Process markdown files ---
    let mut pages: HashMap<String, (String, String)> = HashMap::new(); // slug -> (title, html)

    if docs_src.exists() {
        for entry in fs::read_dir(&docs_src).expect("failed to read docs/src") {
            let entry = entry.unwrap();
            let path = entry.path();

            if path.extension().is_some_and(|e| e == "md") {
                let raw = fs::read_to_string(&path).expect("failed to read markdown file");
                let (fm, body) = Frontmatter::parse(&raw)
                    .unwrap_or_else(|e| panic!("failed to parse {}: {e}", path.display()));

                // Convert markdown to HTML
                let parser = Parser::new_ext(&body, Options::all());
                let mut html_body = String::new();
                html::push_html(&mut html_body, parser);

                // Derive slug from filename
                let slug = fm
                    .slug
                    .clone()
                    .unwrap_or_else(|| {
                        path.file_stem().unwrap().to_string_lossy().to_string()
                    });

                // Render through template (simple string replacement since askama
                // in build scripts is complex — we do manual template expansion)
                let rendered = render_page(&base_tpl, &page_tpl, &fm.title, &fm.description, &html_body);

                let html_path = Path::new(&out_dir).join(format!("{slug}.html"));
                fs::write(&html_path, &rendered).expect("failed to write rendered HTML");

                pages.insert(slug, (fm.title, html_path.to_string_lossy().to_string()));
            }
        }
    }

    // --- Render 404 page ---
    let rendered_404 = render_page(
        &base_tpl,
        &four04_tpl,
        "Page not found",
        "The page you requested could not be found.",
        "<h1>Page not found</h1>\n<p>The page you're looking for doesn't exist.</p>\n<p><a href=\"/\">Go home</a></p>",
    );
    let four04_path = Path::new(&out_dir).join("404.html");
    fs::write(&four04_path, &rendered_404).expect("failed to write 404.html");

    // --- Generate route map ---
    let mut route_map_code = String::from("fn build_route_map() -> std::collections::HashMap<&'static str, &'static str> {\n");
    route_map_code.push_str("    let mut m = std::collections::HashMap::new();\n");

    for (slug, (_title, path)) in &pages {
        route_map_code.push_str(&format!(
            "    m.insert(\"{slug}\", include_str!(r#\"{path}\"#));\n"
        ));
    }

    route_map_code.push_str("    m\n}\n\n");

    // 404 content
    route_map_code.push_str(&format!(
        "const NOT_FOUND_HTML: &str = include_str!(r#\"{}\"#);\n",
        four04_path.display()
    ));

    // CSS content
    route_map_code.push_str(&format!(
        "const STYLE_CSS: &str = include_str!(r#\"{}\"#);\n",
        css_path.display()
    ));

    let routes_path = Path::new(&out_dir).join("routes.rs");
    fs::write(&routes_path, &route_map_code).expect("failed to write routes.rs");
}

/// Simple template renderer — replaces askama block syntax with values.
/// This avoids needing askama's proc macros in build.rs.
fn render_page(base: &str, _page: &str, title: &str, description: &str, body: &str) -> String {
    // The page template "extends" base — we manually compose them.
    // Replace blocks in base with content from page template / params.
    let mut html = base.to_string();

    html = html.replace("{% block title %}park{% endblock %}", title);
    html = html.replace("{% block title %}Page not found{% endblock %}", title);
    html = html.replace("{% block description %}{% endblock %}", description);
    html = html.replace(
        "{% block description %}The page you requested could not be found.{% endblock %}",
        description,
    );

    // For the content block, we need to handle the page template's content
    // Page templates wrap body in the content block
    html = html.replace("{% block content %}{% endblock %}", body);

    html
}
