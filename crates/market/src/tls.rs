//! Dependencies pull in both rustls crypto backends (ring and aws-lc-rs), and rustls then refuses
//! to pick one. Every service calls `init()` first so TLS (WebSockets, BigQuery, metadata) works.
pub fn init() {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
}
