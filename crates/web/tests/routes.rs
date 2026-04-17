use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
    response::{Html, IntoResponse, Response},
    routing::get,
    extract::Path,
};
use http_body_util::BodyExt;
use std::collections::HashMap;
use std::sync::LazyLock;
use tower::ServiceExt;

include!(concat!(env!("OUT_DIR"), "/routes.rs"));

static ROUTES: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(build_route_map);

async fn index() -> Response {
    match ROUTES.get("index") {
        Some(html) => Html(*html).into_response(),
        None => (StatusCode::INTERNAL_SERVER_ERROR, "index page not found").into_response(),
    }
}

async fn page(Path(slug): Path<String>) -> Response {
    match ROUTES.get(slug.as_str()) {
        Some(html) => Html(*html).into_response(),
        None => not_found().await,
    }
}

async fn health() -> &'static str {
    "ok"
}

async fn style_css() -> Response {
    (
        StatusCode::OK,
        [("content-type", "text/css")],
        STYLE_CSS,
    )
        .into_response()
}

async fn not_found() -> Response {
    (StatusCode::NOT_FOUND, Html(NOT_FOUND_HTML)).into_response()
}

fn app() -> Router {
    Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/static/style.css", get(style_css))
        .route("/{slug}", get(page))
        .fallback(not_found)
}

#[tokio::test]
async fn test_index_returns_200() {
    let resp = app()
        .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&body);
    assert!(text.contains("Sunny Side Technologies"));
}

#[tokio::test]
async fn test_about_returns_200() {
    let resp = app()
        .oneshot(Request::builder().uri("/about").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&body);
    assert!(text.contains("About"));
}

#[tokio::test]
async fn test_health_returns_ok() {
    let resp = app()
        .oneshot(Request::builder().uri("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&body[..], b"ok");
}

#[tokio::test]
async fn test_style_css_returns_200() {
    let resp = app()
        .oneshot(Request::builder().uri("/static/style.css").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&body);
    assert!(text.contains("--color-primary"));
    assert!(text.contains("--font-body"));
}

#[tokio::test]
async fn test_not_found_returns_404() {
    let resp = app()
        .oneshot(Request::builder().uri("/nonexistent").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&body);
    assert!(text.contains("Page not found"));
    assert!(text.contains("style.css"));
}
