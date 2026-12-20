use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use warp::{Filter, Reply, http::StatusCode};

use crate::{auth::authorize_run, edge_client::EdgeClient, supabase::Supabase};

#[derive(Debug, Deserialize, Serialize)]
pub struct CancelRequest {
    pub run_uuid: String,
}

/// POST /autoscript/cancel { run_uuid } -> plain text.
/// Only the run's owner or a lab worker may cancel it.
pub fn auto_script_cancel(
    edge: EdgeClient,
    supabase: Supabase,
) -> impl Filter<Extract = (impl warp::Reply,), Error = warp::Rejection> + Clone {
    warp::path!("autoscript" / "cancel")
        .and(warp::post())
        .and(warp::header::optional::<String>("authorization"))
        .and(warp::body::json::<CancelRequest>())
        .and_then(
            move |auth_header: Option<String>, cancel_request: CancelRequest| {
                let edge = edge.clone();
                let supabase = supabase.clone();
                async move {
                    if let Err(err) = authorize_run(
                        &supabase,
                        &edge,
                        auth_header.as_deref(),
                        &cancel_request.run_uuid,
                    )
                    .await
                    {
                        return Ok::<_, Infallible>(
                            warp::reply::with_status(err.message, err.status).into_response(),
                        );
                    }

                    let cancel_response = edge.scripts.cancel(cancel_request.run_uuid).await;
                    match cancel_response {
                        Ok(_response) => {}
                        Err(err) => {
                            return Ok::<_, Infallible>(
                                warp::reply::with_status(
                                    format!("Could not cancel with error ({})", err),
                                    StatusCode::PRECONDITION_FAILED,
                                )
                                .into_response(),
                            );
                        }
                    }

                    Ok::<_, Infallible>(
                        warp::reply::with_status("Cancel request sent", StatusCode::OK)
                            .into_response(),
                    )
                }
            },
        )
}
