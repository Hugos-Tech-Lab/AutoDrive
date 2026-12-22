use std::convert::Infallible;
use std::time::Duration;

use crate::edge_client::EdgeClient;
use futures_util::StreamExt;
use tokio_stream::wrappers::WatchStream;
use warp::{Filter, Reply};

pub fn vehicle_health(
    edge: EdgeClient,
) -> impl Filter<Extract = (impl warp::Reply,), Error = warp::Rejection> + Clone {
    warp::path!("vehicle" / "health")
        .and(warp::get())
        .map(move || edge.vehicle_healths_rx.clone())
        .and_then(|rx| async move {
            let event_stream = WatchStream::new(rx).map(|state| {
                Ok::<_, Infallible>(
                    warp::sse::Event::default()
                        .event("status")
                        .json_data(&state)
                        .unwrap_or_else(|_| warp::sse::Event::default().data("[]")),
                )
            });

            Ok::<_, Infallible>(
                warp::sse::reply(
                    warp::sse::keep_alive()
                        .interval(Duration::from_secs(15))
                        .text("keep-alive")
                        .stream(event_stream),
                )
                .into_response(),
            )
        })
}
