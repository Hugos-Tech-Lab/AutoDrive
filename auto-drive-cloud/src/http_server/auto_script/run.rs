use auto_drive_edge_protocol::auto_drive_edge_service::v1::StartAutoScriptRequest;
use serde::{Deserialize, Serialize};
use warp::{Filter, http::StatusCode};

use crate::{auth::authorize_run, edge_client::EdgeClient, supabase::Supabase};

#[derive(Deserialize)]
pub struct RunAutoScriptPayload {
    pub run_uuid: String,
    pub number_plate: String,
}

#[derive(Serialize)]
struct ApiResponse {
    success: bool,
    message: String,
}

/// POST /autoscript/run { run_uuid, number_plate } -> { success, message }
/// Only the run's owner or a lab worker may deploy it.
pub fn auto_script_run(
    edge: EdgeClient,
    supabase: Supabase,
) -> impl Filter<Extract = (impl warp::Reply,), Error = warp::Rejection> + Clone {
    let edge_client = edge.handle.clone();

    warp::path!("autoscript" / "run")
        .and(warp::post())
        .and(warp::header::optional::<String>("authorization"))
        .and(warp::body::json::<RunAutoScriptPayload>())
        .and_then(
            move |auth_header: Option<String>, payload: RunAutoScriptPayload| {
                let mut edge_client = edge_client.clone();
                let edge = edge.clone();
                let supabase = supabase.clone();

                async move {
                    if let Err(err) = authorize_run(
                        &supabase,
                        &edge,
                        auth_header.as_deref(),
                        &payload.run_uuid,
                    )
                    .await
                    {
                        let reply = warp::reply::json(&ApiResponse {
                            success: false,
                            message: err.message,
                        });
                        return Ok::<_, warp::Rejection>(warp::reply::with_status(
                            reply, err.status,
                        ));
                    }

                    let request = StartAutoScriptRequest {
                        run_uuid: payload.run_uuid,
                        number_plate: payload.number_plate,
                    };

                    match edge_client.start_auto_script(request).await {
                        Ok(response) => {
                            let reply = warp::reply::json(&ApiResponse {
                                success: true,
                                message: format!("Script sent to hardware: {:?}", response),
                            });
                            Ok::<_, warp::Rejection>(warp::reply::with_status(
                                reply,
                                StatusCode::OK,
                            ))
                        }
                        Err(err) => {
                            let reply = warp::reply::json(&ApiResponse {
                                success: false,
                                message: format!("Failed to run auto script: {}", err),
                            });
                            Ok::<_, warp::Rejection>(warp::reply::with_status(
                                reply,
                                StatusCode::INTERNAL_SERVER_ERROR,
                            ))
                        }
                    }
                }
            },
        )
}
