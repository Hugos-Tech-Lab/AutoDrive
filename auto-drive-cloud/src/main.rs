use std::error::Error;

use env_logger::Env;
use log::{info, warn};

use crate::{
    edge_client::EdgeClient, http_server::http_server,
    ignore_incomplete_message::IgnoreIncompleteMessage, stream_token::StreamSigner,
    supabase::Supabase,
};
pub mod auth;
pub mod edge_client;
pub mod grpc_server;
pub mod http_server;
pub mod ignore_incomplete_message;
pub mod stream_token;
pub mod supabase;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    dotenvy::dotenv().ok();

    let logger = env_logger::Builder::from_env(Env::default().default_filter_or("info"))
        .format_source_path(true)
        .build();

    let max_level = logger.filter();
    log::set_boxed_logger(Box::new(IgnoreIncompleteMessage(logger))).unwrap();
    log::set_max_level(max_level);

    #[cfg(feature = "development")]
    info!("auto-drive-cloud launched in development mode");

    #[cfg(feature = "production")]
    {
        const GIT_HASH: &str = env!("GIT_HASH");
        info!("Starting auto-drive-edge in production mode at git hash ({GIT_HASH})");
    }

    let supabase = Supabase::from_env()?;
    let stream_signer = StreamSigner::from_env()?;
    if stream_signer.is_none() {
        warn!("no Cloudflare Stream signing key set: top down web cam stream can't be watched");
    }

    let edge_client_ = EdgeClient::new().await?;
    http_server(edge_client_, supabase, stream_signer).await;

    Ok(())
}

#[cfg(all(feature = "development", feature = "production"))]
compile_error!("Choose either development or production");

#[cfg(not(any(feature = "development", feature = "production")))]
compile_error!("Choose a build environment");
