//! Debug-only simulation transport: pause, continue, and queued fixed steps.

use bevy::prelude::*;

use crate::simulation::SimulationControl;

/// Pause state and queued step requests for the developer transport.
#[derive(Resource, Default)]
pub(crate) struct DevTransport {
    paused: bool,
    pending_steps: usize,
}

impl DevTransport {
    /// Whether the developer transport has paused the game simulation.
    pub(crate) fn is_paused(&self) -> bool {
        self.paused
    }

    /// Pause the simulation and discard partial frame time.
    pub(crate) fn pause(&mut self, control: &mut SimulationControl) {
        self.paused = true;
        control.reset_accumulator();
    }

    /// Resume normal time-driven simulation.
    pub(crate) fn resume(&mut self, control: &mut SimulationControl) {
        self.paused = false;
        control.reset_accumulator();
    }

    /// Pause and queue `ticks` fixed steps for [`Self::take_steps`] to return.
    pub(crate) fn step(&mut self, ticks: usize, control: &mut SimulationControl) {
        self.pause(control);
        self.pending_steps = self.pending_steps.saturating_add(ticks);
    }

    /// Drop queued steps without running them.
    pub(crate) fn clear_pending_steps(&mut self) {
        self.pending_steps = 0;
    }

    /// Consume elapsed frame time and return how many fixed simulation ticks
    /// should run this frame, including any queued steps.
    pub(crate) fn take_steps(&mut self, control: &mut SimulationControl, dt: f64) -> usize {
        let queued = std::mem::take(&mut self.pending_steps);
        if self.paused {
            control.reset_accumulator();
            return queued;
        }
        queued + control.take_steps(dt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f64 = 1.0 / 60.0;

    #[test]
    fn paused_transport_consumes_no_time() {
        let mut control = SimulationControl::default();
        let mut transport = DevTransport::default();
        transport.pause(&mut control);
        assert_eq!(transport.take_steps(&mut control, 1.0), 0);
        transport.resume(&mut control);
        assert_eq!(transport.take_steps(&mut control, TICK * 0.5), 0);
        assert_eq!(transport.take_steps(&mut control, TICK * 0.5), 1);
    }

    #[test]
    fn queued_steps_run_while_paused() {
        let mut control = SimulationControl::default();
        let mut transport = DevTransport::default();
        transport.step(25, &mut control);
        assert!(transport.is_paused());
        assert_eq!(transport.take_steps(&mut control, 1.0), 25);
        assert_eq!(transport.take_steps(&mut control, 1.0), 0);
    }

    #[test]
    fn pending_steps_can_be_cleared() {
        let mut control = SimulationControl::default();
        let mut transport = DevTransport::default();
        transport.step(5, &mut control);
        transport.clear_pending_steps();
        assert_eq!(transport.take_steps(&mut control, 1.0), 0);
    }
}
