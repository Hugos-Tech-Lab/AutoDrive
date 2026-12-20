use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use warp::{Filter, Reply, http::StatusCode};

use crate::{auth::authorize_run, edge_client::EdgeClient, supabase::Supabase};

#[derive(Debug, Deserialize, Serialize)]
pub struct CloneAutoScriptRequest {
    pub existing_run_uuid: String,
}

/// Same shape as /autoscript/run's reply, plus the new run's uuid on success.
#[derive(Serialize)]
struct CloneAutoScriptResponse {
    success: bool,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    run_uuid: Option<String>,
}

/// POST /autoscript/clone { existing_run_uuid } -> { success, message, run_uuid? }
/// Queues a copy of an existing run (same script, owner and comment).
/// Only the run's owner or a lab worker may clone it.
pub fn auto_script_clone(
    edge: EdgeClient,
    supabase: Supabase,
) -> impl Filter<Extract = (impl warp::Reply,), Error = warp::Rejection> + Clone {
    warp::path!("autoscript" / "clone")
        .and(warp::post())
        .and(warp::header::optional::<String>("authorization"))
        .and(warp::body::json::<CloneAutoScriptRequest>())
        .and_then(
            move |auth_header: Option<String>, clone_request: CloneAutoScriptRequest| {
                let edge = edge.clone();
                let supabase = supabase.clone();
                async move {
                    if let Err(err) = authorize_run(
                        &supabase,
                        &edge,
                        auth_header.as_deref(),
                        &clone_request.existing_run_uuid,
                    )
                    .await
                    {
                        let reply = CloneAutoScriptResponse {
                            success: false,
                            message: err.message,
                            run_uuid: None,
                        };
                        return Ok::<_, Infallible>(
                            warp::reply::with_status(warp::reply::json(&reply), err.status)
                                .into_response(),
                        );
                    }

                    let (reply, status) = match edge
                        .scripts
                        .clone_auto_script(clone_request.existing_run_uuid)
                        .await
                    {
                        Ok(run_uuid) => (
                            CloneAutoScriptResponse {
                                success: true,
                                message: "AutoScript cloned".to_string(),
                                run_uuid: Some(run_uuid),
                            },
                            StatusCode::OK,
                        ),
                        Err(err) => (
                            CloneAutoScriptResponse {
                                success: false,
                                message: format!("Could not clone auto script with error ({err})"),
                                run_uuid: None,
                            },
                            StatusCode::PRECONDITION_FAILED,
                        ),
                    };

                    Ok::<_, Infallible>(
                        warp::reply::with_status(warp::reply::json(&reply), status).into_response(),
                    )
                }
            },
        )
}
