//! Fixed-substep time advancement and catch-up clamping.

/// Remaining time below this tolerance is treated as fully advanced.
const STEP_EPSILON: f64 = 1e-9;

/// Limits for integrating elapsed time.
///
/// A single [`Self::advance`] call simulates at most `max_catchup` seconds,
/// split into steps no longer than `max_step` seconds. This keeps long frame
/// stalls or offline gaps from taking an unstable single step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepConfig {
    /// Longest step in seconds passed to the tick callback.
    pub max_step: f64,
    /// Most elapsed time in seconds simulated by one [`Self::advance`] call.
    pub max_catchup: f64,
}

impl Default for StepConfig {
    fn default() -> Self {
        Self {
            max_step: 0.25,
            max_catchup: 300.0,
        }
    }
}

impl StepConfig {
    /// Create limits with the given maximum step and catch-up seconds.
    pub const fn new(max_step: f64, max_catchup: f64) -> Self {
        Self {
            max_step,
            max_catchup,
        }
    }

    /// `max_step` if valid, otherwise a one-second fallback.
    pub fn effective_max_step(self) -> f64 {
        if self.max_step.is_finite() && self.max_step > 0.0 {
            self.max_step
        } else {
            1.0
        }
    }

    /// `max_catchup` if valid, otherwise zero.
    pub fn effective_max_catchup(self) -> f64 {
        if self.max_catchup.is_finite() && self.max_catchup > 0.0 {
            self.max_catchup
        } else {
            0.0
        }
    }

    /// Advance `seconds` in fixed substeps, calling `tick` for each one.
    ///
    /// ```
    /// use clicker_core::StepConfig;
    ///
    /// let mut steps = Vec::new();
    /// StepConfig::new(0.25, 10.0).advance(1.0, |step| steps.push(step));
    /// assert_eq!(steps, [0.25, 0.25, 0.25, 0.25]);
    /// ```
    pub fn advance<F: FnMut(f64)>(self, seconds: f64, mut tick: F) {
        let max_step = self.effective_max_step();
        let max_catchup = self.effective_max_catchup();
        if seconds.is_nan() || seconds <= 0.0 || max_catchup <= 0.0 {
            return;
        }
        let mut remaining = seconds.min(max_catchup);
        while remaining > STEP_EPSILON {
            let step = remaining.min(max_step);
            tick(step);
            remaining -= step;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advance_uses_fixed_substeps() {
        let mut steps = Vec::new();
        StepConfig::new(0.25, 10.0).advance(1.0, |step| steps.push(step));
        assert_eq!(steps, [0.25, 0.25, 0.25, 0.25]);
    }

    #[test]
    fn advance_clamps_long_gaps() {
        let mut total = 0.0;
        StepConfig::new(0.25, 1.0).advance(60.0, |step| total += step);
        assert!((total - 1.0).abs() < 1e-9);
    }

    #[test]
    fn advance_ignores_invalid_inputs() {
        let mut calls = 0;
        let config = StepConfig::new(0.25, 1.0);
        config.advance(f64::NAN, |_| calls += 1);
        config.advance(-3.0, |_| calls += 1);
        config.advance(0.0, |_| calls += 1);
        assert_eq!(calls, 0);

        let mut total = 0.0;
        config.advance(f64::INFINITY, |step| total += step);
        assert!((total - 1.0).abs() < 1e-9);
    }
}
