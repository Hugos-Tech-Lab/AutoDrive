use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use warp::{Filter, Reply, http::StatusCode};

use crate::edge_client::EdgeClient;

#[derive(Debug, Deserialize, Serialize)]
pub struct CloneAutoScriptRequest {
    pub existing_run_uuid: String,
}

pub fn auto_script_clone(
    edge: EdgeClient,
) -> impl Filter<Extract = (impl warp::Reply,), Error = warp::Rejection> + Clone {
    warp::path!("autoscript" / "clone")
        .and(warp::post())
        .and(warp::body::json::<CloneAutoScriptRequest>())
        .and_then(move |cancel_request: CloneAutoScriptRequest| {
            let edge = edge.clone();
            async move {
                let clone_auto_script_response = edge
                    .scripts
                    .clone_auto_script(cancel_request.existing_run_uuid)
                    .await;
                match clone_auto_script_response {
                    Ok(_response) => {}
                    Err(err) => {
                        return Ok::<_, Infallible>(
                            warp::reply::with_status(
                                format!("Could not clone auto script with error ({})", err),
                                StatusCode::PRECONDITION_FAILED,
                            )
                            .into_response(),
                        );
                    }
                }

                Ok::<_, Infallible>(
                    warp::reply::with_status("Clone AutoScript request sent", StatusCode::OK)
                        .into_response(),
                )
            }
        })
}
