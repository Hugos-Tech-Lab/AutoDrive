use std::{
    io,
    sync::{Arc, Mutex},
    thread::{self, JoinHandle},
};

use log::{info, warn};
use the_beginner_car_spi_protocol::{RequestToHardware, ResponseFromHardware};
use the_beginner_car_tcp_protocol::{
    TheBeginnerCarIncomingMessages, TheBeginnerCarOutgoingMessages,
};

use crate::{
    edge_connection::tcp_server::TcpServer,
    position_tracker::{
        CameraMeasurement, ENCODER_INTERVAL, Position, PositionTracker, current_timestamp_ms,
    },
    runtime_mcu_connection::RuntimeMcuConnection,
};

#[derive(Debug, Clone)]
pub struct OfficialPosition {
    runtime_mcu_connection: RuntimeMcuConnection,
    edge_connection: TcpServer,
    position_tracker: Arc<Mutex<PositionTracker>>,
}

impl OfficialPosition {
    pub fn new(runtime_mcu_connection: RuntimeMcuConnection, edge_connection: TcpServer) -> Self {
        Self {
            runtime_mcu_connection,
            edge_connection,
            position_tracker: Arc::new(Mutex::new(PositionTracker::new())),
        }
    }

    pub fn start(&self) -> io::Result<Vec<JoinHandle<()>>> {
        let mut handles = Vec::new();

        // Thread 1: Wheel encoder polling.
        {
            let runtime = self.runtime_mcu_connection.clone();
            let edge_connection = self.edge_connection.clone();
            let tracker = Arc::clone(&self.position_tracker);

            let handle = thread::Builder::new()
                .name("wheel_encoder_reader".to_string())
                .spawn(move || {
                    let mut next_tick = std::time::Instant::now();

                    loop {
                        next_tick += ENCODER_INTERVAL;

                        match runtime.send(RequestToHardware::GetWheelEncoderCounts) {
                            Ok(ResponseFromHardware::WheelEncoderCounts {
                                left_wheel,
                                right_wheel,
                            }) => {
                                let timestamp = current_timestamp_ms();

                                match tracker.lock() {
                                    Ok(mut tracker) => {
                                        tracker.update_wheels(left_wheel, right_wheel, timestamp);
                                        let position = tracker.position();
                                        Self::send_position(&edge_connection, position);
                                    }
                                    Err(err) => {
                                        warn!("Position tracker mutex poisoned: {}", err);
                                        break;
                                    }
                                }
                            }
                            Ok(_) => {
                                warn!("Unexpected response when reading wheel encoders");
                            }
                            Err(_) => {
                                warn!("Failed to read wheel encoder counts");
                            }
                        }

                        let now = std::time::Instant::now();

                        if next_tick > now {
                            thread::sleep(next_tick - now);
                        } else {
                            // We missed this cycle. Don't accumulate
                            // timing drift by trying to catch up.
                            next_tick = now;
                        }
                    }
                })?;

            handles.push(handle);
        }

        // Thread 2: Camera measurements.
        {
            let edge_connection = self.edge_connection.clone();
            let tracker = Arc::clone(&self.position_tracker);

            let handle = thread::Builder::new()
                .name("camera_position_reader".to_string())
                .spawn(move || {
                    let receiver = edge_connection.receiver();

                    loop {
                        match receiver.recv() {
                            Ok(message) => {
                                if let TheBeginnerCarIncomingMessages::NotifyPositionFromCamera {
                                    x,
                                    y,
                                    rotation_radians,
                                    timestamp_unix_epoch_ms,
                                } = message
                                {
                                    let measurement = CameraMeasurement {
                                        x_cm: x,
                                        y_cm: y,
                                        heading_radians: rotation_radians,
                                        timestamp_ms: timestamp_unix_epoch_ms as u64,
                                    };

                                    match tracker.lock() {
                                        Ok(mut tracker) => {
                                            tracker.update_camera(measurement);

                                            let position = tracker.position();

                                            info!(
                                                "Estimated position: x={:.1} cm, y={:.1} cm, heading={:.3} rad (±{:.1} cm)",
                                                position.x_cm,
                                                position.y_cm,
                                                position.rotation_radians,
                                                position.uncertainty_radius_cm
                                            );
                                        }
                                        Err(err) => {
                                            warn!(
                                                "Position tracker mutex poisoned: {}",
                                                err
                                            );
                                            break;
                                        }
                                    }
                                }
                            }
                            Err(err) => {
                                warn!(
                                    "Edge connection receiver disconnected: {}",
                                    err
                                );
                                break;
                            }
                        }
                    }
                })?;

            handles.push(handle);
        }

        Ok(handles)
    }

    fn send_position(edge_connection: &TcpServer, position: Position) {
        edge_connection.send(TheBeginnerCarOutgoingMessages::Position {
            x_cm: position.x_cm,
            y_cm: position.y_cm,
            rotation_radians: position.rotation_radians,
            // uncertainty_radius_cm: position.uncertainty_radius_cm,
            time_since_month_start_ms: position.time_since_month_start_ms,
        });
    }

    pub fn position(&self) -> Option<Position> {
        self.position_tracker
            .lock()
            .ok()
            .map(|tracker| tracker.position())
    }
}
