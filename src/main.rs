use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use axum::{
    Router,
    extract::State,
    http::header,
    response::{Html, IntoResponse},
    routing::{get, post},
};

const HTMX_JS: &str = include_str!("../static/htmx.min.js");

#[derive(Clone, Default)]
struct AppState {
    counter: Arc<AtomicU64>,
}

fn greeting(n: u64) -> String {
    format!(r#"<h1 id="greeting">Hello, World {n}!</h1>"#)
}

async fn index(State(state): State<AppState>) -> Html<String> {
    let n = state.counter.load(Ordering::Relaxed);
    Html(format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Rosaline</title>
  <script src="/htmx.min.js"></script>
</head>
<body>
  {greeting}
  <button hx-post="/increment" hx-target="#greeting" hx-swap="outerHTML">Increment</button>
</body>
</html>"##,
        greeting = greeting(n)
    ))
}

async fn increment(State(state): State<AppState>) -> Html<String> {
    let n = state.counter.fetch_add(1, Ordering::Relaxed) + 1;
    Html(greeting(n))
}

async fn htmx_js() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        HTMX_JS,
    )
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(index))
        .route("/increment", post(increment))
        .route("/htmx.min.js", get(htmx_js))
        .with_state(AppState::default());

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("127.0.0.1:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("Listening on http://{addr}");
    axum::serve(listener, app).await.unwrap();
}
