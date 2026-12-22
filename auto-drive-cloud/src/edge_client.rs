use std::{error::Error, time::Duration};

use log::{info, warn};
use tokio::{sync::watch, time::sleep};
use tonic::transport::Channel;

use crate::edge_client::{auto_scripts::AutoScripts, vehicle::Vehicle};
use auto_drive_edge_protocol::{
    auto_drive_edge_service::v1::{
        GetVehiclesRequest, WatchVehicleHealthRequest,
        auto_drive_edge_service_client::AutoDriveEdgeServiceClient,
    },
    vehicle_health::VehicleHealth,
};

pub mod auto_script;
pub mod auto_scripts;
pub mod grpc_connect;
pub mod logs;
pub mod vehicle;

#[derive(Debug, Clone)]
pub struct EdgeClient {
    pub handle: AutoDriveEdgeServiceClient<Channel>,
    pub vehicles: Vec<Vehicle>,
    pub vehicle_healths_rx: watch::Receiver<Vec<VehicleHealth>>,
    pub scripts: AutoScripts,
}

impl EdgeClient {
    pub async fn new() -> Result<Self, Box<dyn Error>> {
        let mut client = loop {
            #[cfg(feature = "development")]
            let auto_drive_edge_ip = "http://192.168.0.173:50051";
            #[cfg(feature = "production")]
            let auto_drive_edge_ip = "http://100.96.0.1:50051";

            match AutoDriveEdgeServiceClient::connect(auto_drive_edge_ip).await {
                Ok(c) => {
                    info!("Successfully connected to edge service.");
                    break c;
                }
                Err(err) => {
                    warn!("Failed to connect to edge service: {err}. Retrying in 5s...");
                    sleep(Duration::from_secs(5)).await;
                }
            }
        };

        let vehicles = client
            .get_vehicles(GetVehiclesRequest {})
            .await?
            .get_ref()
            .vehicles
            .iter()
            .map(|metadata| Vehicle::new(client.clone(), metadata.number_plate.clone()))
            .collect();

        let scripts = AutoScripts::new(client.clone());

        let (vehicle_healths_tx, vehicle_healths_rx) = watch::channel::<Vec<VehicleHealth>>(vec![]);

        let _watch_vehicle_position_task = tokio::spawn(Self::watch_vehicle_health(
            client.clone(),
            vehicle_healths_tx,
        ));

        Ok(EdgeClient {
            handle: client,
            vehicles,
            scripts,
            vehicle_healths_rx,
        })
    }

    pub async fn watch_vehicle_health(
        client: AutoDriveEdgeServiceClient<Channel>,
        vehicle_healths_tx: watch::Sender<Vec<VehicleHealth>>,
    ) {
        let mut stream = grpc_connect::grpc_connect(
            client.clone(),
            WatchVehicleHealthRequest {},
            AutoDriveEdgeServiceClient::watch_vehicle_health,
        )
        .await;

        loop {
            let response = stream.message().await;
            let response = match response {
                Ok(Some(response)) => response,
                Err(err) => {
                    warn!("error from the edge: {}", err);
                    continue;
                }
                Ok(None) => break,
            };

            let incoming_vehicle_healths = response.hardware;

            vehicle_healths_tx.send_modify(|vehicle_healths| {
                for incoming in incoming_vehicle_healths {
                    match vehicle_healths
                        .iter_mut()
                        .find(|v| v.number_plate == incoming.number_plate)
                    {
                        Some(existing) => {
                            *existing = incoming.into();
                        }
                        None => {
                            vehicle_healths.push(incoming.into());
                        }
                    }
                }
            });
        }

        info!("no longer watching vehicle healths");
    }
}
