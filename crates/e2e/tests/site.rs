use playwright_rs::Playwright;
use std::env;

fn base_url() -> String {
    env::var("PARK_BASE_URL").unwrap_or_else(|_| "http://localhost:3000".to_string())
}

#[tokio::test]
async fn homepage_loads_with_expected_content() {
    let playwright = Playwright::launch().await.expect("failed to launch playwright");
    let browser = playwright.chromium().launch().await.expect("failed to launch browser");
    let page = browser.new_page().await.expect("failed to create page");

    let url = base_url();
    page.goto(&url, None).await.expect("failed to navigate to homepage");

    let title = page.title().await.expect("failed to get title");
    assert!(
        title.contains("Sunny Side Technologies"),
        "expected title to contain 'Sunny Side Technologies', got: {title}"
    );

    let h1 = page.locator("h1").await;
    let h1_text = h1.text_content().await.expect("failed to get h1 text");
    assert!(
        h1_text.as_deref().unwrap_or("").contains("Sunny Side Technologies"),
        "expected h1 to contain 'Sunny Side Technologies', got: {h1_text:?}"
    );

    browser.close().await.expect("failed to close browser");
}

#[tokio::test]
async fn about_page_loads_with_expected_content() {
    let playwright = Playwright::launch().await.expect("failed to launch playwright");
    let browser = playwright.chromium().launch().await.expect("failed to launch browser");
    let page = browser.new_page().await.expect("failed to create page");

    let url = format!("{}/about", base_url());
    page.goto(&url, None).await.expect("failed to navigate to about");

    let title = page.title().await.expect("failed to get title");
    assert!(
        title.contains("About"),
        "expected title to contain 'About', got: {title}"
    );

    let body = page.locator("body").await;
    let body_text = body.text_content().await.expect("failed to get body text");
    assert!(
        body_text.as_deref().unwrap_or("").contains("Sunny Side Technologies"),
        "expected body to mention 'Sunny Side Technologies'"
    );

    browser.close().await.expect("failed to close browser");
}

#[tokio::test]
async fn health_endpoint_returns_ok() {
    let playwright = Playwright::launch().await.expect("failed to launch playwright");
    let browser = playwright.chromium().launch().await.expect("failed to launch browser");
    let page = browser.new_page().await.expect("failed to create page");

    let url = format!("{}/health", base_url());
    page.goto(&url, None).await.expect("failed to navigate to health");

    let body = page.locator("body").await;
    let body_text = body.text_content().await.expect("failed to get body text");
    assert_eq!(
        body_text.as_deref().unwrap_or("").trim(),
        "ok",
        "expected body to be 'ok'"
    );

    browser.close().await.expect("failed to close browser");
}

#[tokio::test]
async fn nonexistent_page_shows_styled_404() {
    let playwright = Playwright::launch().await.expect("failed to launch playwright");
    let browser = playwright.chromium().launch().await.expect("failed to launch browser");
    let page = browser.new_page().await.expect("failed to create page");

    let url = format!("{}/this-page-does-not-exist", base_url());
    page.goto(&url, None).await.expect("failed to navigate to 404");

    let h1 = page.locator("h1").await;
    let h1_text = h1.text_content().await.expect("failed to get h1 text");
    assert!(
        h1_text.as_deref().unwrap_or("").contains("Page not found"),
        "expected h1 to contain 'Page not found', got: {h1_text:?}"
    );

    // Verify stylesheet is linked
    let link = page.locator("link[href='/static/style.css']").await;
    let count = link.count().await.expect("failed to count stylesheet links");
    assert!(count > 0, "expected stylesheet link in 404 page");

    browser.close().await.expect("failed to close browser");
}

#[tokio::test]
async fn css_contains_theme_custom_properties() {
    let playwright = Playwright::launch().await.expect("failed to launch playwright");
    let browser = playwright.chromium().launch().await.expect("failed to launch browser");
    let page = browser.new_page().await.expect("failed to create page");

    let url = format!("{}/static/style.css", base_url());
    page.goto(&url, None).await.expect("failed to navigate to CSS");

    let body = page.locator("body").await;
    let css = body.text_content().await.expect("failed to get CSS text");
    let css = css.unwrap_or_default();

    assert!(css.contains("--color-primary"), "CSS missing --color-primary");
    assert!(css.contains("--color-bg"), "CSS missing --color-bg");
    assert!(css.contains("--font-body"), "CSS missing --font-body");
    assert!(css.contains("--spacing-unit"), "CSS missing --spacing-unit");

    browser.close().await.expect("failed to close browser");
}
