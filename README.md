# small-data
An Application With A Small Amount Of Data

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

## Deploying

`terraform/` deploys the app to Google Cloud, within the free tier: one
e2-micro VM running PostgreSQL, the server, and [Caddy](https://caddyserver.com)
in front for a Let's Encrypt certificate and HTTP/2. The database lives on its
own persistent disk, so the VM can be replaced without losing data.

You need Terraform, the gcloud CLI and Docker, and a project with billing
enabled (the free tier still requires it).

```sh
gcloud auth application-default login
cd terraform
cp terraform.tfvars.example terraform.tfvars   # set project_id
terraform init
terraform apply

# Build and push the image. The VM starts it within a few seconds.
gcloud auth configure-docker us-central1-docker.pkg.dev
docker build -t "$(terraform output -raw image)" ..
docker push "$(terraform output -raw image)"

terraform output url
```

To deploy a new version, build and push again, then run the command from
`terraform output deploy`.

Terraform state holds the database password: keep it private (the local
state file is gitignored). The VM's static IP may cost about $3.65 a month:
Google's free tier page says it's free, but in-use IPv4 addresses are
otherwise billed. Check your billing report.

See [STYLE.md](STYLE.md) for how the code is organised.
