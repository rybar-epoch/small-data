//! HTTPS setup.
//!
//! The app serves HTTPS so that browsers use HTTP/2. Over plain HTTP/1.1,
//! browsers allow only 6 connections per site, and each open tab holds one
//! SSE stream, so a 7th tab would stall. HTTP/2 carries every stream over one
//! connection.

use std::{fs, io::Write, path::Path};

use axum_server::tls_rustls::RustlsConfig;

/// Where the self-signed development certificate is kept (gitignored).
const DEV_CERT_DIR: &str = ".dev-certs";

/// Load the certificate and key named by `TLS_CERT` and `TLS_KEY` (PEM file
/// paths). If neither is set, use a self-signed certificate for localhost,
/// creating it on first run and reusing it after.
///
/// Panics with a message if the configuration is unusable: this runs only at
/// startup.
pub async fn config() -> RustlsConfig {
    let (cert, key) = match (std::env::var("TLS_CERT"), std::env::var("TLS_KEY")) {
        (Ok(cert_path), Ok(key_path)) => (read(&cert_path), read(&key_path)),
        (Err(_), Err(_)) => dev_cert(),
        _ => panic!("set both TLS_CERT and TLS_KEY, or neither"),
    };
    RustlsConfig::from_pem(cert, key)
        .await
        .unwrap_or_else(|e| panic!("invalid TLS certificate or key: {e}"))
}

fn read(path: &str) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|e| panic!("failed to read {path}: {e}"))
}

/// The development certificate and key, created if they don't exist yet.
fn dev_cert() -> (Vec<u8>, Vec<u8>) {
    let dir = Path::new(DEV_CERT_DIR);
    let cert_path = dir.join("localhost.pem");
    let key_path = dir.join("localhost-key.pem");

    if !cert_path.exists() || !key_path.exists() {
        let names = vec!["localhost".to_string(), "127.0.0.1".to_string()];
        let generated = rcgen::generate_simple_self_signed(names)
            .unwrap_or_else(|e| panic!("failed to generate a certificate: {e}"));

        fs::create_dir_all(dir).unwrap_or_else(|e| panic!("failed to create {DEV_CERT_DIR}: {e}"));
        write(&cert_path, &generated.cert.pem(), false);
        write(&key_path, &generated.signing_key.serialize_pem(), true);
        println!(
            "Created a self-signed certificate in {DEV_CERT_DIR}/. Browsers will warn \
             about it once; set TLS_CERT and TLS_KEY to use a real one."
        );
    }

    (
        read(&cert_path.to_string_lossy()),
        read(&key_path.to_string_lossy()),
    )
}

/// Write `contents` to `path`, replacing any existing file.
///
/// A `private` file is created readable only by its owner on Unix. Windows
/// has no equivalent mode bits: the file inherits the permissions of the
/// directory it's in.
fn write(path: &Path, contents: &str, private: bool) {
    let fail = |e| panic!("failed to write {}: {e}", path.display());

    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    if private {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    #[cfg(not(unix))]
    let _ = private;

    options
        .open(path)
        .and_then(|mut file| file.write_all(contents.as_bytes()))
        .unwrap_or_else(fail);
}
