/// Simplified 2-D constant-velocity Kalman filter for track
/// smoothing and prediction.
///
/// State vector:  [x, y, vx, vy]  (4 elements)
/// Measurement:   [x, y]          (2 elements)

use crate::track_types::{Meters, MetersPerSecond, Seconds};

const STATE_DIM: usize = 4;
const PROCESS_NOISE: f64 = 1.0;
const MEAS_NOISE: f64 = 10.0;

/// Kalman filter state: state vector and covariance matrix.
#[derive(Debug, Clone)]
pub struct FilterState {
    pub x: [f64; STATE_DIM],
    pub p: [[f64; STATE_DIM]; STATE_DIM],
}

impl Default for FilterState {
    fn default() -> Self {
        Self {
            x: [0.0; STATE_DIM],
            p: [[0.0; STATE_DIM]; STATE_DIM],
        }
    }
}

impl FilterState {
    /// Set the initial state and default covariance.
    pub fn initialize(
        x_init: Meters,
        y_init: Meters,
        vx_init: MetersPerSecond,
        vy_init: MetersPerSecond,
    ) -> Self {
        let x = [x_init, y_init, vx_init, vy_init];
        let mut p = [[0.0; STATE_DIM]; STATE_DIM];
        p[0][0] = 100.0;
        p[1][1] = 100.0;
        p[2][2] = 10.0;
        p[3][3] = 10.0;
        Self { x, p }
    }

    /// Propagate state forward by `dt` seconds.
    pub fn predict(&mut self, dt: Seconds) {
        self.x[0] += self.x[2] * dt;
        self.x[1] += self.x[3] * dt;

        for i in 0..STATE_DIM {
            self.p[i][i] += PROCESS_NOISE * dt;
        }
    }

    /// Incorporate a position measurement [x, y].
    pub fn update(&mut self, meas: &[f64; 2]) {
        let y1 = meas[0] - self.x[0];
        let y2 = meas[1] - self.x[1];

        let s11 = self.p[0][0] + MEAS_NOISE;
        let s22 = self.p[1][1] + MEAS_NOISE;

        let k1 = self.p[0][0] / s11;
        let k2 = self.p[1][1] / s22;
        let k3 = self.p[2][0] / s11;
        let k4 = self.p[3][1] / s22;

        self.x[0] += k1 * y1;
        self.x[1] += k2 * y2;
        self.x[2] += k3 * y1;
        self.x[3] += k4 * y2;

        self.p[0][0] *= 1.0 - k1;
        self.p[1][1] *= 1.0 - k2;
        self.p[2][0] *= 1.0 - k3;
        self.p[3][1] *= 1.0 - k4;
    }

    /// Filtered X position.
    pub fn position_x(&self) -> Meters {
        self.x[0]
    }

    /// Filtered Y position.
    pub fn position_y(&self) -> Meters {
        self.x[1]
    }

    /// Filtered X velocity.
    pub fn velocity_x(&self) -> MetersPerSecond {
        self.x[2]
    }

    /// Filtered Y velocity.
    pub fn velocity_y(&self) -> MetersPerSecond {
        self.x[3]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initialize_state_vector() {
        let f = FilterState::initialize(100.0, 200.0, 10.0, 20.0);
        assert_eq!(f.position_x(), 100.0);
        assert_eq!(f.position_y(), 200.0);
        assert_eq!(f.velocity_x(), 10.0);
        assert_eq!(f.velocity_y(), 20.0);
    }

    #[test]
    fn test_initialize_covariance() {
        let f = FilterState::initialize(0.0, 0.0, 0.0, 0.0);
        assert_eq!(f.p[0][0], 100.0);
        assert_eq!(f.p[1][1], 100.0);
        assert_eq!(f.p[2][2], 10.0);
        assert_eq!(f.p[3][3], 10.0);
        assert_eq!(f.p[0][1], 0.0);
    }

    #[test]
    fn test_predict_moves_state() {
        let mut f = FilterState::initialize(100.0, 200.0, 10.0, 20.0);
        f.predict(1.0);
        assert!((f.position_x() - 110.0).abs() < 1e-12);
        assert!((f.position_y() - 220.0).abs() < 1e-12);
        assert_eq!(f.velocity_x(), 10.0);
        assert_eq!(f.velocity_y(), 20.0);
    }

    #[test]
    fn test_predict_increases_covariance() {
        let mut f = FilterState::initialize(0.0, 0.0, 0.0, 0.0);
        let p00_before = f.p[0][0];
        f.predict(1.0);
        assert!(f.p[0][0] > p00_before);
    }

    #[test]
    fn test_update_moves_toward_measurement() {
        let mut f = FilterState::initialize(100.0, 200.0, 0.0, 0.0);
        f.update(&[110.0, 210.0]);
        assert!(f.position_x() > 100.0);
        assert!(f.position_x() < 110.0);
        assert!(f.position_y() > 200.0);
        assert!(f.position_y() < 210.0);
    }

    #[test]
    fn test_update_reduces_covariance() {
        let mut f = FilterState::initialize(0.0, 0.0, 0.0, 0.0);
        let p00_before = f.p[0][0];
        f.update(&[0.0, 0.0]);
        assert!(f.p[0][0] < p00_before);
    }

    #[test]
    fn test_predict_then_update_cycle() {
        let mut f = FilterState::initialize(0.0, 0.0, 10.0, 5.0);
        f.predict(1.0);
        f.update(&[10.0, 5.0]);
        assert!((f.position_x() - 10.0).abs() < 5.0);
        assert!((f.position_y() - 5.0).abs() < 5.0);
    }

    #[test]
    fn test_multiple_updates_converge() {
        let mut f = FilterState::initialize(0.0, 0.0, 0.0, 0.0);
        for _ in 0..20 {
            f.predict(0.1);
            f.update(&[100.0, 50.0]);
        }
        assert!((f.position_x() - 100.0).abs() < 5.0);
        assert!((f.position_y() - 50.0).abs() < 5.0);
    }

    #[test]
    fn test_zero_dt_predict_no_change() {
        let mut f = FilterState::initialize(100.0, 200.0, 10.0, 20.0);
        f.predict(0.0);
        assert_eq!(f.position_x(), 100.0);
        assert_eq!(f.position_y(), 200.0);
    }
}
