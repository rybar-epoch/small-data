mod counter_store;
mod db;
mod error;
mod routes;
mod state;
#[cfg(test)]
mod test_support;
mod tls;

use std::net::SocketAddr;

use counter_store::CounterStore;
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

    let counter_store = match std::env::var("COUNTER_STORE").as_deref() {
        Ok("postgres") | Err(_) => {
            let database_url = std::env::var("DATABASE_URL")
                .expect("DATABASE_URL must be set (`cargo run` sets it for the local database)");
            let db = db::connect(&database_url).await.unwrap_or_else(|e| {
                panic!("failed to connect to the database and migrate it: {e}")
            });
            CounterStore::Postgres(db)
        }
        Ok("memory") => CounterStore::memory(),
        Ok(other) => panic!("invalid COUNTER_STORE {other:?}: expected \"postgres\" or \"memory\""),
    };
    let state = AppState::new(counter_store)
        .await
        .unwrap_or_else(|e| panic!("failed to load the initial counter value: {e}"));

    let app = routes::router(state);
    let tls = tls::config().await;

    println!("Listening on https://localhost:{port}");
    axum_server::bind_rustls(addr, tls)
        .serve(app.into_make_service())
        .await
        .unwrap_or_else(|e| panic!("server error on {addr}: {e}"));
}
