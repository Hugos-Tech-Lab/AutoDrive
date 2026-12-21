use log::warn;
use std::convert::Infallible;
use warp::{Filter, Reply, http::StatusCode};

use crate::{auth::authenticate, stream_token::StreamSigner, supabase::Supabase};

/// GET /stream/token -> { token, expires_at }.
/// Lets any signed-in user play the lab's live stream.
pub fn stream_token(
    supabase: Supabase,
    signer: Option<StreamSigner>,
) -> impl Filter<Extract = (impl warp::Reply,), Error = warp::Rejection> + Clone {
    warp::path!("stream" / "token")
        .and(warp::get())
        .and(warp::header::optional::<String>("authorization"))
        .and_then(move |auth_header: Option<String>| {
            let supabase = supabase.clone();
            let signer = signer.clone();
            async move {
                if let Err(err) = authenticate(&supabase, auth_header.as_deref()).await {
                    return Ok::<_, Infallible>(
                        warp::reply::with_status(err.message, err.status).into_response(),
                    );
                }

                let Some(signer) = signer else {
                    return Ok(warp::reply::with_status(
                        "The live stream is not set up",
                        StatusCode::SERVICE_UNAVAILABLE,
                    )
                    .into_response());
                };

                Ok(match signer.sign() {
                    // Personal and short-lived: never to be cached.
                    Ok(token) => warp::reply::with_header(
                        warp::reply::json(&token),
                        "cache-control",
                        "no-store",
                    )
                    .into_response(),
                    Err(err) => {
                        warn!("could not sign a stream token: {err:#}");
                        warp::reply::with_status(
                            "Could not open the live stream",
                            StatusCode::INTERNAL_SERVER_ERROR,
                        )
                        .into_response()
                    }
                })
            }
        })
}
