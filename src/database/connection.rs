use dotenvy::dotenv;
use rustls::crypto::aws_lc_rs;
use std::env;
use surrealdb::Surreal;
use surrealdb::engine::remote::ws::{Client, Ws, Wss};
use surrealdb::opt::auth::Root;

pub async fn init_db() -> Surreal<Client> {
    // Both ring (via reqwest) and aws-lc-rs (via surrealdb) are compiled into
    // the unified rustls crate, so rustls cannot auto-select a provider.
    // Install aws-lc-rs explicitly before any TLS config is built.
    let _ = aws_lc_rs::default_provider().install_default();

    dotenv().ok();

    let db_url = env::var("SURREAL_URL").expect("SURREAL_URL must be set");
    let db_user = env::var("SURREAL_USER").expect("SURREAL_USER must be set");
    let db_pass = env::var("SURREAL_PASS").expect("SURREAL_PASS must be set");
    let db_name = env::var("SURREAL_DB").expect("SURREAL_DB must be set");
    let db_ns = env::var("SURREAL_NS").expect("SURREAL_NS must be set");

    // Both engines prepend the scheme themselves, so strip any scheme in
    // SURREAL_URL and pick TLS (`wss://`) vs plain (`ws://`) from it.
    let raw_url = db_url.trim();
    let (scheme, host) = match raw_url.split_once("://") {
        Some((scheme, rest)) => (scheme.to_ascii_lowercase(), rest),
        None => (String::new(), raw_url),
    };

    let db = match scheme.as_str() {
        "wss" | "https" => Surreal::new::<Wss>(host).await,
        _ => Surreal::new::<Ws>(host).await,
    }
    .expect("Failed to connect to database");

    db.signin(Root {
        username: db_user,
        password: db_pass,
    })
    .await
    .expect("Failed to sign in to database");

    db.use_ns(&db_ns)
        .use_db(&db_name)
        .await
        .expect("Failed to use namespace or database");

    db
}
