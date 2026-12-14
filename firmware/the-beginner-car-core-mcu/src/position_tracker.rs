use log::warn;
use nalgebra::{SMatrix, SVector};
use std::{
    collections::VecDeque,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use the_beginner_car_tcp_protocol::Position;

// ============================================================
// CONFIGURATION
// ============================================================

pub const ENCODER_INTERVAL: Duration = Duration::from_millis(10);

const HISTORY_DURATION_MS: u32 = 300;

// Hardware values:
// Wheel radius = 32 mm = 0.032 m
// Wheel base (distance between wheels) = 153 mm = 0.153 m
const WHEEL_RADIUS_METERS: f64 = 0.032;
const WHEEL_BASE_METERS: f64 = 0.153;

// Effective counts per wheel revolution, AFTER quadrature
// decoding and including any gearbox ratio.
const COUNTS_PER_REVOLUTION: f64 = 48.0;

// Process noise (in meters^2/s and radians^2/s). Tune experimentally.
const PROCESS_NOISE_POSITION: f64 = 0.01;
const PROCESS_NOISE_HEADING: f64 = 0.02;

// Camera measurement noise (variances in meters^2 and radians^2).
const CAMERA_NOISE_POSITION: f64 = 0.0004;
const CAMERA_NOISE_HEADING: f64 = 0.025;

// ============================================================
// TYPES
// ============================================================

/// Internal state vector: [x_meters, y_meters, heading_radians]
type State = SVector<f64, 3>;
type Covariance = SMatrix<f64, 3, 3>;

#[derive(Debug, Clone)]
pub struct KalmanPosition {
    pub x_cm: f32,
    pub y_cm: f32,
    pub rotation_radians: f32,
    /// 1-sigma 2D position uncertainty radius in cm (grows as accuracy decreases).
    /// Multiply by 2.4477 for a 95% confidence circle.
    pub uncertainty_radius_cm: f32,
    /// 1-sigma heading uncertainty in radians.
    pub heading_uncertainty_radians: f32,
    pub time_since_month_start_ms: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct WheelMovement {
    pub timestamp_ms: u32,
    pub delta_left: i32,
    pub delta_right: i32,
}

#[derive(Debug, Clone)]
pub struct HistoricalState {
    pub timestamp_ms: u32,
    pub state: State,
    pub covariance: Covariance,
    // Wheel movement used to reach this state
    // from the previous historical state.
    pub movement: Option<WheelMovement>,
}

// ============================================================
// POSITION TRACKER
// ============================================================

#[derive(Debug)]
pub struct PositionTracker {
    history: VecDeque<HistoricalState>,
    left_wheel_counts: Option<i32>,
    right_wheel_counts: Option<i32>,
}

impl Default for PositionTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl PositionTracker {
    pub fn new() -> Self {
        let initial_state = State::zeros();
        let initial_covariance = Covariance::identity() * 1.0;

        let mut history = VecDeque::new();

        history.push_back(HistoricalState {
            timestamp_ms: current_timestamp_ms(),
            state: initial_state,
            covariance: initial_covariance,
            movement: None,
        });

        Self {
            history,
            left_wheel_counts: None,
            right_wheel_counts: None,
        }
    }

    // --------------------------------------------------------
    // ENCODER UPDATE
    // --------------------------------------------------------

    pub fn update_wheels(&mut self, left_counts: i32, right_counts: i32, timestamp_ms: u32) {
        // First reading establishes our encoder baseline and aligns the initial timestamp.
        let (previous_left, previous_right) =
            match (self.left_wheel_counts, self.right_wheel_counts) {
                (Some(left), Some(right)) => (left, right),
                _ => {
                    self.left_wheel_counts = Some(left_counts);
                    self.right_wheel_counts = Some(right_counts);
                    if let Some(initial) = self.history.back_mut() {
                        initial.timestamp_ms = timestamp_ms;
                    }
                    return;
                }
            };

        // Handle signed encoder counter rollover.
        let delta_left = left_counts.wrapping_sub(previous_left);
        let delta_right = right_counts.wrapping_sub(previous_right);

        self.left_wheel_counts = Some(left_counts);
        self.right_wheel_counts = Some(right_counts);

        let movement = WheelMovement {
            timestamp_ms,
            delta_left,
            delta_right,
        };

        let Some(previous_state) = self.history.back().cloned() else {
            return;
        };

        let (state, covariance) = predict(
            &previous_state.state,
            &previous_state.covariance,
            &movement,
            previous_state.timestamp_ms,
        );

        self.history.push_back(HistoricalState {
            timestamp_ms,
            state,
            covariance,
            movement: Some(movement),
        });

        self.trim_history(timestamp_ms);
    }

    // --------------------------------------------------------
    // CAMERA UPDATE
    // --------------------------------------------------------

    pub fn update_camera(&mut self, camera_position: &Position) {
        if self.history.is_empty() {
            return;
        }

        // Find the closest historical state.
        let Some(index) = self
            .history
            .iter()
            .enumerate()
            .min_by_key(|(_, state)| {
                state
                    .timestamp_ms
                    .abs_diff(camera_position.time_since_month_start_ms)
            })
            .map(|(index, _)| index)
        else {
            return;
        };

        let historical_timestamp = self.history[index].timestamp_ms;

        // Don't apply measurements outside our history window.
        if historical_timestamp.abs_diff(camera_position.time_since_month_start_ms) > 15 {
            warn!(
                "Camera measurement too far from history: {} ms",
                historical_timestamp.abs_diff(camera_position.time_since_month_start_ms)
            );
            return;
        }

        // Correct the historical state.
        {
            let historical = &mut self.history[index];

            let (state, covariance) =
                camera_correct(&historical.state, &historical.covariance, &camera_position);

            historical.state = state;
            historical.covariance = covariance;
        }

        // Replay all subsequent wheel movements.
        for i in (index + 1)..self.history.len() {
            let previous = self.history[i - 1].clone();

            let Some(movement) = self.history[i].movement else {
                continue;
            };

            let (state, covariance) = predict(
                &previous.state,
                &previous.covariance,
                &movement,
                previous.timestamp_ms,
            );

            self.history[i].state = state;
            self.history[i].covariance = covariance;
        }
    }

    // --------------------------------------------------------
    // CURRENT POSITION
    // --------------------------------------------------------

    pub fn kalman_position(&self) -> KalmanPosition {
        match self.history.back() {
            Some(latest) => {
                // Variances are in meters^2; compute 2D RMS radius and convert to cm.
                let var_x = latest.covariance[(0, 0)].max(0.0);
                let var_y = latest.covariance[(1, 1)].max(0.0);
                let var_heading = latest.covariance[(2, 2)].max(0.0);

                let uncertainty_radius_cm = ((var_x + var_y).sqrt() * 100.0) as f32;
                let heading_uncertainty_radians = var_heading.sqrt() as f32;

                KalmanPosition {
                    x_cm: (latest.state[0] * 100.0) as f32,
                    y_cm: (latest.state[1] * 100.0) as f32,
                    rotation_radians: latest.state[2] as f32,
                    uncertainty_radius_cm,
                    heading_uncertainty_radians,
                    time_since_month_start_ms: latest.timestamp_ms,
                }
            }
            None => KalmanPosition {
                x_cm: 0.0,
                y_cm: 0.0,
                rotation_radians: 0.0,
                // Matches initial_covariance = Identity * 1.0 -> sqrt(1.0 + 1.0) * 100 cm
                uncertainty_radius_cm: (2.0_f64.sqrt() * 100.0) as f32,
                heading_uncertainty_radians: 1.0,
                time_since_month_start_ms: current_timestamp_ms(),
            },
        }
    }

    pub fn position(&self) -> Position {
        let kalman_position = self.kalman_position();

        Position {
            x_mm: (kalman_position.x_cm * 100.0) as u16,
            y_mm: (kalman_position.y_cm * 100.0) as u16,
            heading_degrees: kalman_position
                .rotation_radians
                .to_degrees()
                .rem_euclid(360.0)
                .round() as u16,
            time_since_month_start_ms: kalman_position.time_since_month_start_ms,
        }
    }

    // --------------------------------------------------------
    // HISTORY CLEANUP
    // --------------------------------------------------------

    fn trim_history(&mut self, newest_timestamp: u32) {
        while self.history.len() > 2 {
            let Some(oldest) = self.history.front() else {
                break;
            };

            if newest_timestamp.saturating_sub(oldest.timestamp_ms) > HISTORY_DURATION_MS {
                self.history.pop_front();
            } else {
                break;
            }
        }
    }
}

// ============================================================
// DIFFERENTIAL DRIVE EKF PREDICTION
// ============================================================

fn predict(
    previous_state: &State,
    previous_covariance: &Covariance,
    movement: &WheelMovement,
    previous_timestamp_ms: u32,
) -> (State, Covariance) {
    let dt = movement.timestamp_ms.saturating_sub(previous_timestamp_ms) as f64 / 1000.0;

    if dt <= 0.0 {
        return (*previous_state, *previous_covariance);
    }

    let meters_per_count =
        (2.0 * std::f64::consts::PI * WHEEL_RADIUS_METERS) / COUNTS_PER_REVOLUTION;

    let left_distance = movement.delta_left as f64 * meters_per_count;
    let right_distance = movement.delta_right as f64 * meters_per_count;

    let distance = (left_distance + right_distance) / 2.0;
    let heading_change = (right_distance - left_distance) / WHEEL_BASE_METERS;

    let heading = previous_state[2];
    let middle_heading = heading + heading_change / 2.0;

    let mut state = *previous_state;

    state[0] += distance * middle_heading.cos();
    state[1] += distance * middle_heading.sin();
    state[2] = normalize_angle(heading + heading_change);

    // Jacobian of the differential-drive motion model.
    let mut f = Covariance::identity();
    f[(0, 2)] = -distance * middle_heading.sin();
    f[(1, 2)] = distance * middle_heading.cos();

    // Process noise.
    let mut q = Covariance::zeros();
    q[(0, 0)] = PROCESS_NOISE_POSITION * dt;
    q[(1, 1)] = PROCESS_NOISE_POSITION * dt;
    q[(2, 2)] = PROCESS_NOISE_HEADING * dt;

    let covariance = f * previous_covariance * f.transpose() + q;

    (state, covariance)
}

// ============================================================
// CAMERA EKF CORRECTION
// ============================================================

fn camera_correct(
    previous_state: &State,
    previous_covariance: &Covariance,
    camera_position: &Position,
) -> (State, Covariance) {
    // Convert camera cm measurements into internal meters.
    let z = State::new(
        (camera_position.x_mm as f64) / 100.0,
        (camera_position.y_mm as f64) / 100.0,
        camera_position.heading_degrees as f64,
    );

    // H = identity because camera measures X, Y and heading.
    let h = Covariance::identity();

    let r = Covariance::from_diagonal(&State::new(
        CAMERA_NOISE_POSITION,
        CAMERA_NOISE_POSITION,
        CAMERA_NOISE_HEADING,
    ));

    let innovation = State::new(
        z[0] - previous_state[0],
        z[1] - previous_state[1],
        normalize_angle(z[2] - previous_state[2]),
    );

    let innovation_covariance = h * previous_covariance * h.transpose() + r;

    let Some(inverse) = innovation_covariance.try_inverse() else {
        warn!("Camera EKF correction failed: singular matrix");
        return (*previous_state, *previous_covariance);
    };

    let gain = previous_covariance * h.transpose() * inverse;
    let mut state = previous_state + gain * innovation;
    state[2] = normalize_angle(state[2]);

    // Joseph form for better numerical stability.
    let identity = Covariance::identity();
    let correction = identity - gain * h;

    let covariance =
        correction * previous_covariance * correction.transpose() + gain * r * gain.transpose();

    (state, covariance)
}

// ============================================================
// UTILITIES
// ============================================================

fn normalize_angle(angle: f64) -> f64 {
    (angle + std::f64::consts::PI).rem_euclid(2.0 * std::f64::consts::PI) - std::f64::consts::PI
}

pub fn current_timestamp_ms() -> u32 {
    let unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;

    const MS_PER_DAY: u64 = 86_400_000;
    let total_days = unix_ms / MS_PER_DAY;
    let ms_into_day = unix_ms % MS_PER_DAY;

    // Civil date from Unix epoch days (Howard Hinnant's algorithm)
    let z = total_days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day_of_month = doy - (153 * mp + 2) / 5 + 1;

    let days_since_month_start = day_of_month - 1;
    (days_since_month_start * MS_PER_DAY + ms_into_day) as u32
}

/// Computes milliseconds elapsed since the start of the current UTC month.
/// Note: A max 31-day month has 2,678,400,000 ms, which fits safely in `u32` (max ~4.29B).
fn time_since_month_start_ms(timestamp_ms: u64) -> u32 {
    const MS_PER_DAY: u64 = 86_400_000;
    let total_days = timestamp_ms / MS_PER_DAY;
    let ms_into_day = timestamp_ms % MS_PER_DAY;

    // Civil date from Unix epoch days (Howard Hinnant's algorithm)
    let z = total_days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day_of_month = doy - (153 * mp + 2) / 5 + 1; // 1-indexed

    let days_since_month_start = day_of_month - 1;
    (days_since_month_start * MS_PER_DAY + ms_into_day) as u32
}
