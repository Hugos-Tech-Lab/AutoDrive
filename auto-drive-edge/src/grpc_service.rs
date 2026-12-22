use std::pin::Pin;

use futures_util::{Stream, StreamExt};
use log::warn;
use the_beginner_car_tcp_protocol::{Position, TheBeginnerCarIncomingMessages};
use tokio::sync::watch;
use tokio_stream::wrappers::{ReceiverStream, WatchStream};
use tonic::{Request, Response, Status};

use auto_drive_edge_protocol::{
    auto_drive_edge_service::v1::{
        AutoScriptMetadata, CancelAutoScriptRequest, CancelAutoScriptResponse,
        CloneAutoScriptRequest, CloneAutoScriptResponse, EnqueueAutoScriptRequest,
        EnqueueAutoScriptResponse, GetVehiclesRequest, GetVehiclesResponse,
        InspectAutoScriptSourceRequest, InspectAutoScriptSourceResponse,
        NotifyVehiclePositionFromCameraRequest, NotifyVehiclePositionFromCameraResponse,
        StartAutoScriptRequest, StartAutoScriptResponse, WatchAutoScriptLogsRequest,
        WatchAutoScriptLogsResponse, WatchAutoScriptsRequest, WatchAutoScriptsResponse,
        WatchVehicleHealthRequest, WatchVehicleHealthResponse, WatchVehicleLogsRequest,
        WatchVehicleLogsResponse, WatchVehiclePositionRequest, WatchVehiclePositionResponse,
        auto_drive_edge_service_server::AutoDriveEdgeService,
    },
    auto_script_permission_level::AutoScriptPermissionLevel,
    vehicle_health::VehicleHealth,
};

use crate::{auto_script_director::AutoScriptDirector, vehicle::the_beginner_car::TheBeginnerCar};

pub struct GrpcService {
    auto_script_director: AutoScriptDirector,
    the_beginner_cars: Vec<TheBeginnerCar>,
}

impl GrpcService {
    pub fn new(
        auto_script_director: AutoScriptDirector,
        the_beginner_cars: Vec<TheBeginnerCar>,
    ) -> Self {
        Self {
            auto_script_director,
            the_beginner_cars,
        }
    }
}
#[tonic::async_trait]
impl AutoDriveEdgeService for GrpcService {
    async fn get_vehicles(
        &self,
        _request: Request<GetVehiclesRequest>,
    ) -> Result<Response<GetVehiclesResponse>, Status> {
        let vehicles = self
            .the_beginner_cars
            .iter()
            .map(|vehicle| vehicle.metadata().clone().into())
            .collect();

        Ok(Response::new(GetVehiclesResponse { vehicles }))
    }

    async fn inspect_auto_script_source(
        &self,
        request: Request<InspectAutoScriptSourceRequest>,
    ) -> Result<Response<InspectAutoScriptSourceResponse>, Status> {
        let auto_script = match self
            .auto_script_director
            .inspect_auto_script_source(&request.get_ref().existing_run_uuid)
        {
            Ok(auto_script) => auto_script,
            Err(err) => {
                return Err(Status::failed_precondition(format!(
                    "Error getting AutoScript: ({err})",
                )));
            }
        };

        Ok(Response::new(InspectAutoScriptSourceResponse {
            uploaded_auto_script: auto_script.to_vec(),
        }))
    }

    type WatchAutoScriptsStream = std::pin::Pin<
        Box<
            dyn futures_util::Stream<Item = Result<WatchAutoScriptsResponse, Status>>
                + Send
                + 'static,
        >,
    >;

    async fn watch_auto_scripts(
        &self,
        _request: Request<WatchAutoScriptsRequest>,
    ) -> Result<Response<Self::WatchAutoScriptsStream>, Status> {
        let stream = self.auto_script_director.stream();
        let scripts = stream.map(|auto_script_director| {
            let scripts: Vec<AutoScriptMetadata> = auto_script_director
                .iter()
                .map(|auto_script| auto_script.metadata.clone().into())
                .collect();

            Ok(WatchAutoScriptsResponse { scripts })
        });

        Ok(Response::new(Box::pin(scripts)))
    }

    async fn clone_auto_script(
        &self,
        request: Request<CloneAutoScriptRequest>,
    ) -> Result<Response<CloneAutoScriptResponse>, Status> {
        let existing_run_uuid = &request.get_ref().existing_run_uuid;
        match self
            .auto_script_director
            .clone_auto_script(existing_run_uuid)
        {
            Some(run_uuid) => Ok(Response::new(CloneAutoScriptResponse { run_uuid })),
            None => Err(Status::not_found(format!(
                "no auto script with run uuid {existing_run_uuid}"
            ))),
        }
    }

    async fn enqueue_auto_script(
        &self,
        request: Request<EnqueueAutoScriptRequest>,
    ) -> Result<Response<EnqueueAutoScriptResponse>, Status> {
        let request = request.into_inner();

        let run_uuid = self
            .auto_script_director
            .new_auto_script(
                request.owner_name,
                request.owner_comment,
                request.data,
                AutoScriptPermissionLevel::Standard,
            )
            .await;
        Ok(Response::new(EnqueueAutoScriptResponse { run_uuid }))
    }

    async fn start_auto_script(
        &self,
        request: Request<StartAutoScriptRequest>,
    ) -> Result<Response<StartAutoScriptResponse>, Status> {
        let request = request.into_inner();

        let _ = self
            .auto_script_director
            .start_auto_script(request.number_plate, request.run_uuid)
            .await; // TODO: use this error

        Ok(Response::new(StartAutoScriptResponse {}))
    }

    async fn cancel_auto_script(
        &self,
        request: Request<CancelAutoScriptRequest>,
    ) -> Result<Response<CancelAutoScriptResponse>, Status> {
        let request = request.into_inner();
        self.auto_script_director.cancel(request.run_uuid).await;
        Ok(Response::new(CancelAutoScriptResponse {}))
    }

    type WatchAutoScriptLogsStream =
        Pin<Box<dyn Stream<Item = Result<WatchAutoScriptLogsResponse, Status>> + Send + 'static>>;

    async fn watch_auto_script_logs(
        &self,
        request: Request<WatchAutoScriptLogsRequest>,
    ) -> Result<Response<Self::WatchAutoScriptLogsStream>, Status> {
        let request = request.into_inner();
        let auto_script = self
            .auto_script_director
            .auto_script(request.run_uuid.clone())
            .await;
        let Some(auto_script) = auto_script else {
            return Err(Status::not_found(format!(
                "AutoScript '{}' does not exist",
                request.run_uuid
            )));
        };

        let stream = auto_script.payload.logs.stream_with_history().await;
        let scripts = stream.map(|log| {
            let log_message = match log {
                Ok(log) => log,
                Err(err) => {
                    return Err(Status::not_found(format!(
                        "Broadcast stream error: ({})",
                        err
                    )));
                }
            };

            Ok(WatchAutoScriptLogsResponse {
                log_message: Some(log_message.into()),
            })
        });

        Ok(Response::new(Box::pin(scripts)))
    }

    type WatchVehicleLogsStream = ReceiverStream<Result<WatchVehicleLogsResponse, Status>>;

    async fn watch_vehicle_logs(
        &self,
        _request: Request<WatchVehicleLogsRequest>,
    ) -> Result<Response<Self::WatchVehicleLogsStream>, Status> {
        return Err(Status::not_found("NOT IMPLEMENTED".to_string()));
    }

    type WatchVehicleHealthStream =
        Pin<Box<dyn Stream<Item = Result<WatchVehicleHealthResponse, Status>> + Send + 'static>>;

    async fn watch_vehicle_health(
        &self,
        _request: Request<WatchVehicleHealthRequest>,
    ) -> Result<Response<Self::WatchVehicleHealthStream>, Status> {
        let receivers: Vec<_> = self
            .the_beginner_cars
            .iter()
            .map(|vehicle| vehicle.vehicle_health())
            .collect();

        fn snapshot(
            receivers: &[watch::Receiver<VehicleHealth>],
        ) -> Result<WatchVehicleHealthResponse, Status> {
            let hardware = receivers
                .iter()
                .map(|rx| rx.borrow().clone().into())
                .collect();

            Ok(WatchVehicleHealthResponse { hardware })
        }

        let initial = snapshot(&receivers);
        let changes = futures_util::stream::select_all(
            receivers.iter().cloned().map(WatchStream::from_changes),
        );
        let stream = futures_util::stream::once(async move { initial })
            .chain(changes.map(move |_| snapshot(&receivers)));

        Ok(Response::new(Box::pin(stream)))
    }

    type WatchVehiclePositionStream =
        Pin<Box<dyn Stream<Item = Result<WatchVehiclePositionResponse, Status>> + Send + 'static>>;

    async fn watch_vehicle_position(
        &self,
        request: Request<WatchVehiclePositionRequest>,
    ) -> Result<Response<Self::WatchVehiclePositionStream>, Status> {
        let number_plate = request.get_ref().number_plate.clone();

        let vehicle = self
            .the_beginner_cars
            .iter()
            .find(|vehicle| vehicle.number_plate() == number_plate);

        let Some(vehicle) = vehicle else {
            return Err(Status::not_found("NOT FOUND".to_string()));
        };

        let rx = vehicle.position();
        let stream = tokio_stream::wrappers::WatchStream::new(rx).filter_map(move |position| {
            let number_plate = number_plate.clone();
            async move {
                let position = position?;
                Some(Ok(WatchVehiclePositionResponse {
                    position: Some(
                        auto_drive_edge_protocol::auto_drive_edge_service::v1::Position {
                            number_plate,
                            x_mm: position.x_mm.into(),
                            y_mm: position.y_mm.into(),
                            heading_degrees: position.heading_degrees.into(),
                            time_since_month_start_ms: position.time_since_month_start_ms,
                        },
                    ),
                }))
            }
        });

        Ok(Response::new(Box::pin(stream)))
    }

    async fn notify_vehicle_position_from_camera(
        &self,
        request: Request<NotifyVehiclePositionFromCameraRequest>,
    ) -> Result<Response<NotifyVehiclePositionFromCameraResponse>, Status> {
        let request = request.get_ref();

        for position in request.positions.iter() {
            let vehicle = self
                .the_beginner_cars
                .iter()
                .find(|vehicle| vehicle.number_plate() == position.number_plate);

            let Some(vehicle) = vehicle else {
                warn!(
                    "vehicle with number plate ({}) not found",
                    position.number_plate
                );
                continue;
            };

            let Ok(x_mm) = u16::try_from(position.x_mm) else {
                warn!("x_mm ({}) does not fit in u16", position.x_mm);
                continue;
            };

            let Ok(y_mm) = u16::try_from(position.y_mm) else {
                warn!("y_mm ({}) does not fit in u16", position.y_mm);
                continue;
            };

            let Ok(heading_degrees) = u16::try_from(position.heading_degrees) else {
                warn!(
                    "heading_degrees ({}) does not fit in u16",
                    position.heading_degrees
                );
                continue;
            };

            vehicle
                .send(TheBeginnerCarIncomingMessages::NotifyPositionFromCamera {
                    position: Position {
                        x_mm,
                        y_mm,
                        heading_degrees,
                        time_since_month_start_ms: position.time_since_month_start_ms,
                    },
                })
                .await;
        }

        Ok(Response::new(NotifyVehiclePositionFromCameraResponse {}))
    }
}
