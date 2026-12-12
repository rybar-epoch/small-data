# Production image: the server binary alone, on a minimal base.
# Build with `docker build -t small-data .`; see README.md, "Deploying".

FROM rust:1-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked

# distroless/cc has the C runtime the binary links against, and nothing else.
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /src/target/release/small-data /usr/local/bin/small-data
# The server writes its self-signed certificate to .dev-certs/ in the working
# directory, so it must be writable by the nonroot user.
WORKDIR /home/nonroot
ENTRYPOINT ["/usr/local/bin/small-data"]
