//! `blind-rank-server`: host Blind Rank rooms over websockets.
//!
//! `BLIND_RANK_ADDR` sets the listen address, `BLIND_RANK_UI` a built UI folder to serve.

use blind_rank_server::config::*;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let addr = std::env::var(ADDR_ENV).unwrap_or_else(|_| DEFAULT_ADDR.to_string());
    let ui_dir = std::env::var_os(UI_DIR_ENV).map(Into::into);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    eprintln!("Blind Rank server listening on {}", listener.local_addr()?);
    blind_rank_server::run(listener, ui_dir).await
}
