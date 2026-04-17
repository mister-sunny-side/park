use axum::{
    Router,
    extract::Path,
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::get,
};
use std::collections::HashMap;
use std::sync::LazyLock;

include!(concat!(env!("OUT_DIR"), "/routes.rs"));

static ROUTES: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(build_route_map);

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/static/style.css", get(style_css))
        .route("/{slug}", get(page))
        .fallback(not_found);

    let addr = "0.0.0.0:3000";
    tracing::info!("park-web listening on {addr}");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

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
