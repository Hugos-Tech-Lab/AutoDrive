use std::sync::Arc;

use auto_drive_edge_protocol::{
    auto_drive_edge_service::v1::{
        WatchVehiclePositionRequest, auto_drive_edge_service_client::AutoDriveEdgeServiceClient,
    },
    position::Position,
};
use futures_util::Stream;
use log::{info, warn};
use tokio::{sync::watch, task::JoinHandle};
use tokio_stream::wrappers::WatchStream;
use tonic::transport::Channel;

use crate::edge_client::{grpc_connect::grpc_connect, logs::Logs};

// // TODO FILL THIS
// #[derive(Debug, Clone, Serialize, Deserialize)]
// pub struct McuStatus {
//     cpu_perc: f32,
//     // ...
// }

// #[derive(Debug, Clone, Serialize, Deserialize)]
// pub struct VehicleHardwareStatus {
//     pub wifi_mcu: McuStatus,
//     pub wasm_mcu: McuStatus,
// }

#[derive(Debug, Clone)]
pub struct Vehicle {
    pub number_plate: String,
    pub logs: Logs,
    // TODO: use vehicle position
    vehicle_position: watch::Receiver<Option<Position>>,
    _watch_vehicle_position_task: Arc<JoinHandle<()>>,
    // status: watch::Receiver<Option<Status>>,
}

impl Vehicle {
    pub fn new(client: AutoDriveEdgeServiceClient<Channel>, number_plate: String) -> Self {
        let logs = Logs::from_vehicle(client.clone(), number_plate.clone());

        let (vehicle_position_tx, vehicle_position_rx) = watch::channel::<Option<Position>>(None);

        let watch_vehicle_position_task = tokio::spawn(watch_vehicle_position(
            client.clone(),
            vehicle_position_tx,
            number_plate.clone(),
        ));

        Self {
            number_plate,
            logs,
            vehicle_position: vehicle_position_rx,
            _watch_vehicle_position_task: Arc::new(watch_vehicle_position_task),
        }
    }

    pub fn vehicle_position(&self) -> impl Stream<Item = Option<Position>> + Send + Sync + 'static {
        WatchStream::new(self.vehicle_position.clone())
    }
}

async fn watch_vehicle_position(
    client: AutoDriveEdgeServiceClient<Channel>,
    vehicle_position: watch::Sender<Option<Position>>,
    number_plate: String,
) {
    let mut stream = grpc_connect(
        client.clone(),
        WatchVehiclePositionRequest {
            number_plate: number_plate.clone(),
        },
        AutoDriveEdgeServiceClient::watch_vehicle_position,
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

        let position = response.position.map(|position| position.into());

        vehicle_position.send_modify(|vehicle_position| *vehicle_position = position);
    }

    info!("no longer watching vehicle ({number_plate}) position");
}
