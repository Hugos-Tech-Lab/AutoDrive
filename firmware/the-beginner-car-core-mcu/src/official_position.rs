use std::{
    io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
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
    received_position_from_camera: Arc<AtomicBool>,
}

impl OfficialPosition {
    pub fn new(runtime_mcu_connection: RuntimeMcuConnection, edge_connection: TcpServer) -> Self {
        Self {
            runtime_mcu_connection,
            edge_connection,
            position_tracker: Arc::new(Mutex::new(PositionTracker::new())),
            received_position_from_camera: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn start(&self) -> io::Result<Vec<JoinHandle<()>>> {
        let mut handles = Vec::new();

        {
            let runtime = self.runtime_mcu_connection.clone();
            let edge_connection = self.edge_connection.clone();
            let tracker = Arc::clone(&self.position_tracker);
            let received_position_from_camera = Arc::clone(&self.received_position_from_camera);

            let handle = thread::Builder::new()
                .name("wheel_encoder_reader".to_string())
                .spawn(move || {
                    let mut next_tick = std::time::Instant::now();

                    let mut previous_position_x_cm: f32 = 0.0;
                    let mut previous_position_y_cm: f32 = 0.0;
                    let mut previous_position_heading_radians: f32 = 0.0;
                    let mut was_inside = true;

                    loop {
                        next_tick += ENCODER_INTERVAL;

                        match runtime.send(RequestToHardware::GetWheelEncoderCounts) {
                            Ok(ResponseFromHardware::WheelEncoderCounts {
                                left_wheel,
                                right_wheel,
                            }) => {
                                let timestamp = current_timestamp_ms();

                                let position = match tracker.lock() {
                                    Ok(mut tracker) => {
                                        tracker.update_wheels(left_wheel, right_wheel, timestamp);
                                        tracker.position()
                                    }
                                    Err(err) => {
                                        warn!("Position tracker mutex poisoned: {}", err);
                                        break;
                                    }
                                };

                                if !(position.x_cm == previous_position_x_cm
                                    && position.y_cm == previous_position_y_cm
                                    && position.rotation_radians
                                        == previous_position_heading_radians)
                                {
                                    previous_position_x_cm = position.x_cm;
                                    previous_position_y_cm = position.y_cm;
                                    previous_position_heading_radians = position.rotation_radians;

                                    let should_stop =
                                        if received_position_from_camera.load(Ordering::Acquire) {
                                            let is_inside = Self::is_inside_boundaries(
                                                position.x_cm,
                                                position.y_cm,
                                            );
                                            let exited_room = was_inside && !is_inside;
                                            was_inside = is_inside;
                                            exited_room
                                        } else {
                                            false
                                        };

                                    Self::on_position(
                                        &edge_connection,
                                        &runtime,
                                        &position,
                                        should_stop,
                                    );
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
                            // timing drift by trying to catch up, and
                            // yield briefly so FreeRTOS IDLE feeds task_wdt.
                            next_tick = now;
                            thread::sleep(Duration::from_millis(1));
                        }
                    }
                })?;

            handles.push(handle);
        }

        // Camera measurements
        {
            let tracker = Arc::clone(&self.position_tracker);
            let received_position_from_camera = Arc::clone(&self.received_position_from_camera);

            self.edge_connection.on_message(move |message| {
                if let TheBeginnerCarIncomingMessages::NotifyPositionFromCamera {
                    x_cm,
                    y_cm,
                    time_since_month_start_ms,
                    rotation_radians,
                } = *message
                {
                    let measurement = CameraMeasurement {
                        x_cm,
                        y_cm,
                        heading_radians: rotation_radians,
                        timestamp_ms: time_since_month_start_ms as u32,
                    };

                    match tracker.lock() {
                        Ok(mut tracker) => {
                            tracker.update_camera(measurement);
                            received_position_from_camera.store(true, Ordering::Release);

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
                            warn!("Position tracker mutex poisoned: {}", err);
                        }
                    }
                }
            });
        }

        Ok(handles)
    }

    fn on_position(
        edge_connection: &TcpServer,
        runtime_mcu_connection: &RuntimeMcuConnection,
        position: &Position,
        should_stop: bool,
    ) {
        edge_connection.send(TheBeginnerCarOutgoingMessages::Position {
            x_cm: position.x_cm,
            y_cm: position.y_cm,
            rotation_radians: position.rotation_radians,
            // uncertainty_radius_cm: position.uncertainty_radius_cm,
            time_since_month_start_ms: position.time_since_month_start_ms,
        });

        if should_stop {
            if let Err(err) = runtime_mcu_connection.send(RequestToHardware::StopAutoScript) {
                warn!("Failed to send StopAutoScript: {:?}", err);
            }
        }
    }

    pub fn position(&self) -> Option<Position> {
        self.position_tracker
            .lock()
            .ok()
            .map(|tracker| tracker.position())
    }

    fn is_inside_boundaries(x: f32, y: f32) -> bool {
        const DOOR_STEP_CORNER_X: f32 = 455.0;
        const DOOR_STEP_CORNER_Y: f32 = 254.5;

        let min_x = DOOR_STEP_CORNER_X - 162.0; // 293.0
        let mid_x = DOOR_STEP_CORNER_X - 30.1; // 424.9
        let max_x = DOOR_STEP_CORNER_X + 69.3; // 524.3

        let min_y = DOOR_STEP_CORNER_Y - 121.2; // 133.3
        let mid_y = DOOR_STEP_CORNER_Y - 30.1; // 224.4
        let max_y = DOOR_STEP_CORNER_Y; // 254.5

        let in_left_section = (min_x..=mid_x).contains(&x) && (min_y..=max_y).contains(&y);
        let in_right_section = (mid_x..=max_x).contains(&x) && (min_y..=mid_y).contains(&y);

        in_left_section || in_right_section
    }
}
