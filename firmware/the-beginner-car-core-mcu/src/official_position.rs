use std::{
    io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use log::warn;
use the_beginner_car_spi_protocol::{RequestToHardware, ResponseFromHardware};
use the_beginner_car_tcp_protocol::{
    Position, TheBeginnerCarIncomingMessages, TheBeginnerCarOutgoingMessages,
};

use crate::{
    edge_connection::tcp_server::TcpServer,
    position_tracker::{ENCODER_INTERVAL, PositionTracker, current_timestamp_ms},
    runtime_mcu_connection::RuntimeMcuConnection,
    spawn_thread::spawn_thread,
};

const CAMERA_EXPIRATION_MS: u32 = 5_000;

#[derive(Debug, Clone)]
pub struct OfficialPosition {
    runtime_mcu_connection: RuntimeMcuConnection,
    edge_connection: TcpServer,
    position_tracker: Arc<Mutex<PositionTracker>>,
    last_camera_timestamp_ms: Arc<AtomicU32>,
    is_inside_boundaries: Arc<AtomicBool>,
}

impl OfficialPosition {
    pub fn new(
        runtime_mcu_connection: RuntimeMcuConnection,
        edge_connection: TcpServer,
        is_inside_boundaries: Arc<AtomicBool>,
    ) -> Self {
        Self {
            runtime_mcu_connection,
            edge_connection,
            position_tracker: Arc::new(Mutex::new(PositionTracker::new())),
            last_camera_timestamp_ms: Arc::new(AtomicU32::new(0)),
            is_inside_boundaries,
        }
    }

    /// Returns whether the vehicle is currently inside the boundaries (false if camera fix expired).
    pub fn is_inside(&self) -> bool {
        self.is_inside_boundaries.load(Ordering::Acquire)
    }

    pub fn start(&self) -> io::Result<Vec<JoinHandle<()>>> {
        let mut handles = Vec::new();

        {
            let runtime = self.runtime_mcu_connection.clone();
            let edge_connection = self.edge_connection.clone();
            let tracker = Arc::clone(&self.position_tracker);
            let last_camera_ts = Arc::clone(&self.last_camera_timestamp_ms);
            let is_inside_atomic = Arc::clone(&self.is_inside_boundaries);

            let handle = spawn_thread(c"wheel_encoder_reader", 5, 8 * 1024, move || {
                let mut next_tick = std::time::Instant::now();

                let mut previous_position_x_mm: u16 = 0;
                let mut previous_position_y_mm: u16 = 0;
                let mut previous_position_heading_degrees: u16 = 0;
                let mut was_in_bounds = false;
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

                            let last_cam = last_camera_ts.load(Ordering::Acquire);
                            let has_valid_camera = last_cam != 0
                                && timestamp.saturating_sub(last_cam) <= CAMERA_EXPIRATION_MS;

                            let is_in_bounds = has_valid_camera
                                && Self::check_coordinates_in_boundaries(
                                    position.x_mm,
                                    position.y_mm,
                                );

                            is_inside_atomic.store(is_in_bounds, Ordering::Relaxed);

                            if !(position.x_mm == previous_position_x_mm
                                && position.y_mm == previous_position_y_mm
                                && position.heading_degrees == previous_position_heading_degrees)
                            {
                                previous_position_x_mm = position.x_mm;
                                previous_position_y_mm = position.y_mm;
                                previous_position_heading_degrees = position.heading_degrees;

                                let should_emergency_stop;
                                if was_in_bounds && !is_in_bounds {
                                    should_emergency_stop = true;
                                } else {
                                    should_emergency_stop = false;
                                }

                                was_in_bounds = is_in_bounds;

                                Self::on_official_position(
                                    &edge_connection,
                                    &runtime,
                                    &position,
                                    should_emergency_stop,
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
            let last_camera_ts = Arc::clone(&self.last_camera_timestamp_ms);
            let is_inside_atomic = Arc::clone(&self.is_inside_boundaries);

            self.edge_connection.on_message(move |message| {
                if let TheBeginnerCarIncomingMessages::NotifyPositionFromCamera { position } =
                    message
                {
                    match tracker.lock() {
                        Ok(mut tracker) => {
                            let position = Position {
                                x_mm: position.x_mm,
                                y_mm: position.y_mm,
                                heading_degrees: position.heading_degrees,
                                time_since_month_start_ms: current_timestamp_ms(), // TODO: fix this hack, check why timestamp is off
                            };
                            tracker.update_camera(&position);
                            let position = tracker.position();

                            // Record local receipt time and immediately update boundary state
                            last_camera_ts.store(current_timestamp_ms(), Ordering::Release);
                            let inside =
                                Self::check_coordinates_in_boundaries(position.x_mm, position.y_mm);
                            is_inside_atomic.store(inside, Ordering::Release);

                            // info!(
                            //     "Estimated position: x={:.1} cm, y={:.1} cm, heading={:.3} rad (±{:.1} cm)",
                            //     position.x_cm,
                            //     position.y_cm,
                            //     position.rotation_radians,
                            //     position.uncertainty_radius_cm
                            // );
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

    fn on_official_position(
        edge_connection: &TcpServer,
        runtime_mcu_connection: &RuntimeMcuConnection,
        position: &Position,
        should_emergency_stop: bool,
    ) {
        edge_connection.send(TheBeginnerCarOutgoingMessages::OfficialPosition {
            position: Some(position.clone()),
        });

        let _ = runtime_mcu_connection.send(RequestToHardware::NotifyOfficialPosition {
            position: the_beginner_car_spi_protocol::Position {
                x_mm: position.x_mm,
                y_mm: position.y_mm,
                heading_degrees: position.heading_degrees,
                time_since_month_start_ms: position.time_since_month_start_ms,
            },
        });

        if should_emergency_stop {
            dbg!("e-stop");
            if let Err(err) = runtime_mcu_connection.send(RequestToHardware::EmergencyStop {
                heading_decidegrees: 0,
            }) {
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

    fn check_coordinates_in_boundaries(x_mm: u16, y_mm: u16) -> bool {
        const DOOR_STEP_CORNER_X_MM: u16 = 4550;
        const DOOR_STEP_CORNER_Y_MM: u16 = 2545;

        let min_x_mm = DOOR_STEP_CORNER_X_MM - 1620; // 2930
        let mid_x_mm = DOOR_STEP_CORNER_X_MM - 301; // 4249
        let max_x_mm = DOOR_STEP_CORNER_X_MM + 693; // 5243

        let min_y_mm = DOOR_STEP_CORNER_Y_MM - 1212; // 1333
        let mid_y_mm = DOOR_STEP_CORNER_Y_MM - 301; // 2244
        let max_y_mm = DOOR_STEP_CORNER_Y_MM; // 2545

        let in_left_section =
            (min_x_mm..=mid_x_mm).contains(&x_mm) && (min_y_mm..=max_y_mm).contains(&y_mm);
        let in_right_section =
            (mid_x_mm..=max_x_mm).contains(&x_mm) && (min_y_mm..=mid_y_mm).contains(&y_mm);

        in_left_section || in_right_section
    }
}
