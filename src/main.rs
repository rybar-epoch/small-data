mod error;
mod routes;
mod state;
#[cfg(test)]
mod test_support;
mod tls;

use std::net::SocketAddr;

use state::AppState;

#[tokio::main]
async fn main() {
    let port: u16 = match std::env::var("PORT") {
        Ok(port) => port
            .parse()
            .unwrap_or_else(|e| panic!("invalid PORT {port:?}: {e}")),
        Err(_) => 3000,
    };
    let addr = SocketAddr::from(([127, 0, 0, 1], port));

    let app = routes::router(AppState::default());
    let tls = tls::config().await;

    println!("Listening on https://localhost:{port}");
    axum_server::bind_rustls(addr, tls)
        .serve(app.into_make_service())
        .await
        .unwrap_or_else(|e| panic!("server error on {addr}: {e}"));
}
