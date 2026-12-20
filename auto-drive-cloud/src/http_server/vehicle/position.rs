use std::convert::Infallible;
use std::time::Duration;

use crate::edge_client::EdgeClient;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use warp::{Filter, Reply, http::StatusCode};

#[derive(Debug, Deserialize, Serialize)]
pub struct VehiclePositionRequest {
    pub number_plate: String,
}

pub fn vehicle_position(
    edge: EdgeClient,
) -> impl Filter<Extract = (impl warp::Reply,), Error = warp::Rejection> + Clone {
    warp::path!("vehicle" / "position")
        .and(warp::get())
        .and(warp::query::<VehiclePositionRequest>())
        .and_then(move |req: VehiclePositionRequest| {
            let edge = edge.clone();
            async move {
                let target_plate = req.number_plate.trim();

                let Some(vehicle) = edge
                    .vehicles
                    .iter()
                    .find(|v| v.number_plate.eq(target_plate))
                else {
                    return Ok::<_, warp::Rejection>(
                        warp::reply::with_status(
                            format!("Vehicle with number plate '{}' not found", target_plate),
                            StatusCode::NOT_FOUND,
                        )
                        .into_response(),
                    );
                };

                let event_stream = vehicle.vehicle_position().map(|position| {
                    Ok::<_, Infallible>(
                        warp::sse::Event::default()
                            .event("position")
                            .json_data(&position)
                            .unwrap_or_else(|_| warp::sse::Event::default().data("{}")),
                    )
                });

                Ok::<_, warp::Rejection>(
                    warp::sse::reply(
                        warp::sse::keep_alive()
                            .interval(Duration::from_secs(15))
                            .text("keep-alive")
                            .stream(event_stream),
                    )
                    .into_response(),
                )
            }
        })
}
