# small-data
A Basic Ticket Aplication With Folders And Related Tickets

## Running locally

You need Rust and Docker.

```sh
docker compose up -d   # start the local PostgreSQL database
cargo run              # applies migrations, then serves the app
```

Open https://localhost:3000. The first run creates a self-signed certificate
in `.dev-certs/`, which your browser will warn about once.

`cargo run` and `cargo test` connect to the local database via
`.cargo/config.toml`. To use another database, set `DATABASE_URL`.

## Configuration

| Variable                 | Default                     | Meaning                    |
|--------------------------|-----------------------------|----------------------------|
| `COUNTER_STORE`          | `postgres`                  | Where the counter is kept: `postgres`, or `memory` (lost on restart, no database needed) |
| `DATABASE_URL`           | the local database (cargo)  | PostgreSQL connection URL; unused when `COUNTER_STORE=memory` |
| `PORT`                   | `3000`                      | HTTPS port                 |
| `TLS_CERT` / `TLS_KEY`   | self-signed, in `.dev-certs/` | PEM certificate and key  |

See [STYLE.md](STYLE.md) for how the code is organised.
