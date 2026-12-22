use log::info;
use warp::Filter;

use crate::{
    edge_client::EdgeClient,
    http_server::{
        auto_script::{
            cancel::auto_script_cancel, clone::auto_script_clone, enqueue::auto_script_enqueue,
            inspect::auto_script_inspect, logs::auto_script_logs, overview::auto_script_overview,
            run::auto_script_run,
        },
        stream_token::stream_token,
        vehicle::{health::vehicle_health, overview::vehicle_overview, position::vehicle_position},
    },
    stream_token::StreamSigner,
    supabase::Supabase,
};
pub mod auto_script;
pub mod stream_token;
pub mod vehicle;

pub async fn http_server(
    edge: EdgeClient,
    supabase: Supabase,
    stream_signer: Option<StreamSigner>,
) {
    let server = tokio::spawn(async move {
        let auto_script_cancel = auto_script_cancel(edge.clone(), supabase.clone());
        let auto_script_enqueue = auto_script_enqueue(edge.clone(), supabase.clone());
        let auto_script_logs = auto_script_logs(edge.clone());
        let auto_script_overview = auto_script_overview(edge.clone());
        let auto_script_run = auto_script_run(edge.clone(), supabase.clone());
        let auto_script_clone = auto_script_clone(edge.clone(), supabase.clone());
        let auto_script_inspect = auto_script_inspect(edge.clone());

        let vehicle_overview = vehicle_overview(edge.clone());
        let vehicle_position = vehicle_position(edge.clone());
        let vehicle_health = vehicle_health(edge.clone());

        let stream_token = stream_token(supabase.clone(), stream_signer);

        let cors = warp::cors()
            .allow_methods(vec!["GET", "POST", "PUT", "DELETE", "OPTIONS"])
            .allow_headers(vec!["content-type", "authorization"]);

        #[cfg(feature = "development")]
        let cors = cors.allow_origin("http://localhost:5173");
        #[cfg(feature = "production")]
        let cors = cors.allow_origin("https://autodrive.hugostechlab.com");

        #[cfg(feature = "production")]
        let cors = cors.allow_origin("https://editor.autodrive.hugostechlab.com");

        // This is for @vldr to make his life easier while working on the editor
        let cors = cors.allow_origin("http://localhost:8080");

        let routes = auto_script_cancel
            .or(auto_script_enqueue)
            .or(auto_script_logs)
            .or(auto_script_overview)
            .or(auto_script_run)
            .or(vehicle_overview)
            .or(vehicle_position)
            .or(vehicle_health)
            .or(auto_script_clone)
            .or(auto_script_inspect)
            .or(stream_token)
            .with(cors);

        let address = ([0, 0, 0, 0], 3030);
        info!("serving HTTP to {address:?}");

        warp::serve(routes).run(address).await;
    });

    server.await.unwrap();
}
