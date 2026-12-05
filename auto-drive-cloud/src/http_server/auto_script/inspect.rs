use serde::{Deserialize, Serialize};
use std::convert::Infallible;
use warp::{Filter, Reply, http::StatusCode};

use crate::edge_client::EdgeClient;

#[derive(Debug, Deserialize, Serialize)]
pub struct AutoScriptInspectRequest {
    pub run_uuid: String,
}

pub fn auto_script_inspect(
    edge: EdgeClient,
) -> impl Filter<Extract = (impl warp::Reply,), Error = warp::Rejection> + Clone {
    warp::path!("autoscript" / "inspect")
        .and(warp::post())
        .and(warp::body::json::<AutoScriptInspectRequest>())
        .and_then(move |cancel_request: AutoScriptInspectRequest| {
            let edge = edge.clone();
            async move {
                let inspect_response = edge
                    .scripts
                    .inspect_auto_script_source(cancel_request.run_uuid)
                    .await;
                let response = match inspect_response {
                    Ok(response) => response,
                    Err(err) => {
                        return Ok::<_, Infallible>(
                            warp::reply::with_status(
                                format!("Could not inspect auto script with error ({})", err),
                                StatusCode::PRECONDITION_FAILED,
                            )
                            .into_response(),
                        );
                    }
                };

                Ok::<_, Infallible>(
                    warp::reply::with_status(response, StatusCode::OK).into_response(),
                )
            }
        })
}
