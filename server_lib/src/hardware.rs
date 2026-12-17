use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use plottery_lib::*;

use crate::{
    acceleration::{acceleration_path::V2Speed, speed_delay_handler::SpeedDelayHandler},
    telemetry::Telemetry,
    Axis,
};

/// XY moves publish telemetry and check the abort flag once per this many steps.
const ABORT_CHECK_STEPS: i64 = 50;

pub trait HardwareExecutor {
    fn set_dir(&mut self, axis: Axis, forward: bool);
    fn step(&mut self, axis: Axis);
    /// Waits until `delay_nanos` have passed since the last step on `axis`.
    fn wait_axis(&mut self, axis: Axis, delay_nanos: u32);
    /// Waits until `delay_nanos` have passed since the last step on either
    /// X or Y, so interleaved X and Y steps are spaced uniformly in time.
    fn wait_xy(&mut self, delay_nanos: u32);
    fn set_enabled(&mut self, enabled: bool);
}

#[derive(Debug)]
pub struct Hardware<E: HardwareExecutor> {
    enabled: bool,

    x: i32,
    y: i32,
    head_down: bool,
    /// How far the head went down, so it is lifted by as much whatever the settings are then.
    head_steps_down: i32,
    steps: u64,

    abort: Arc<AtomicBool>,
    telemetry: Arc<Telemetry>,

    hardware_profile: crate::pins::HardwareProfile,
    executor: E,
}

impl<E: HardwareExecutor> Hardware<E> {
    pub fn new(hardware_profile: crate::pins::HardwareProfile, executor: E) -> Self {
        Self {
            enabled: false,
            x: 0,
            y: 0,
            head_down: false,
            head_steps_down: 0,
            steps: 0,
            abort: Arc::new(AtomicBool::new(false)),
            telemetry: Arc::default(),
            hardware_profile,
            executor,
        }
    }

    /// A stand-in at `other`'s position and head state, with its own abort flag, telemetry and step count.
    pub fn at_state_of<O: HardwareExecutor>(other: &Hardware<O>, executor: E) -> Self {
        let mut hardware = Self::new(other.hardware_profile, executor);
        hardware.enabled = other.enabled;
        hardware.x = other.x;
        hardware.y = other.y;
        hardware.head_down = other.head_down;
        hardware.head_steps_down = other.head_steps_down;
        hardware
    }

    /// Shares `flag` so another thread can stop XY moves mid-step.
    pub fn with_abort_flag(mut self, flag: Arc<AtomicBool>) -> Self {
        self.abort = flag;
        self
    }

    /// Publishes the live state to `telemetry` for other threads to read.
    pub fn with_telemetry(mut self, telemetry: Arc<Telemetry>) -> Self {
        self.telemetry = telemetry;
        self.publish();
        self
    }

    pub fn abort_flag(&self) -> Arc<AtomicBool> {
        self.abort.clone()
    }

    fn publish(&self) {
        self.telemetry
            .store(self.x, self.y, self.steps, self.head_down, self.enabled);
    }

    /// All X, Y and head steps taken so far.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    pub fn aborted(&self) -> bool {
        self.abort.load(Ordering::Relaxed)
    }

    pub fn clear_abort(&self) {
        self.abort.store(false, Ordering::Relaxed);
    }

    pub fn executor(&self) -> &E {
        &self.executor
    }

    pub fn executor_mut(&mut self) -> &mut E {
        &mut self.executor
    }

    pub fn get_hardware_profile(&self) -> &crate::pins::HardwareProfile {
        &self.hardware_profile
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn is_head_down(&self) -> bool {
        self.head_down
    }

    pub fn get_pos(&self) -> V2 {
        V2::new(
            self.x as f32 * self.hardware_profile.dist_per_step_axis_cm,
            self.y as f32 * self.hardware_profile.dist_per_step_axis_cm,
        )
    }

    pub fn set_origin(&mut self) {
        self.x = 0;
        self.y = 0;
        self.publish();
    }

    // speed_fraction: fraction from 0 to 1 that is mapped to speed_min to speed_max
    fn move_steps(
        &mut self,
        movement: V2i,
        speed_handler: &SpeedDelayHandler,
        speed_fraction_start: f32,
        speed_fraction_end: f32,
    ) {
        self.executor.set_dir(Axis::X, movement.x > 0);
        self.executor.set_dir(Axis::Y, movement.y > 0);

        let directions_signs = V2i::new(
            if movement.x > 0 { 1 } else { -1 },
            if movement.y > 0 { 1 } else { -1 },
        );

        let mut stepped_x = 0_i64;
        let mut stepped_y = 0_i64;

        // in i64: it holds the steps of both axes together and their products for every move
        let steps_x = i64::from(movement.x).abs();
        let steps_y = i64::from(movement.y).abs();
        let total_steps = steps_x + steps_y;
        if total_steps == 0 {
            return;
        }

        // The interleaved steps lie uniformly along the segment, the k-th of
        // N at path distance L * k / N. Spacing them in time by delay * L / N
        // makes the speed setting the pen speed along the path at every
        // angle: factor 1 axis-aligned, 0.707 at 45°.
        let path_factor = (steps_x as f64).hypot(steps_y as f64) / total_steps as f64;

        while stepped_x < steps_x || stepped_y < steps_y {
            if (stepped_x + stepped_y) % ABORT_CHECK_STEPS == 0 {
                self.publish();
                if self.aborted() {
                    return;
                }
            }
            let moved_fraction = (stepped_x as f32 + stepped_y as f32) / total_steps as f32;
            let speed_fraction =
                speed_fraction_start + (speed_fraction_end - speed_fraction_start) * moved_fraction;

            let delay_nanos = (speed_handler.get_delay_nanos(speed_fraction.clamp(0.0, 1.0))
                * path_factor)
                .round() as u32;

            // X steps while it is behind the line from the start to the target. Y steps only while it has
            // steps left: a move along X alone stays on that line, where Y would step first.
            let x_is_behind = steps_x * stepped_y > steps_y * stepped_x;
            self.executor.wait_xy(delay_nanos);
            if stepped_y >= steps_y || (stepped_x < steps_x && x_is_behind) {
                stepped_x += 1;
                self.x += directions_signs.x;
                self.executor.step(Axis::X);
            } else {
                stepped_y += 1;
                self.y += directions_signs.y;
                self.executor.step(Axis::Y);
            }
            self.steps += 1;
        }
        self.publish();
    }

    pub fn move_to(
        &mut self,
        speed_fraction_start: f32,
        pos: V2Speed,
        speed_handler: &SpeedDelayHandler,
    ) {
        let delta = ((pos.point - self.get_pos()) / self.hardware_profile.dist_per_step_axis_cm)
            .round_to_int();
        if delta.is_zero() {
            return;
        }
        self.move_steps(delta, speed_handler, speed_fraction_start, pos.speed);
    }

    pub fn set_head(
        &mut self,
        down: bool,
        head_travel_beyond_paper_cm: f32,
        acceleration_distance: f32,
        speed_handler: SpeedDelayHandler,
    ) {
        if self.head_down == down {
            return;
        }

        self.executor.set_dir(Axis::Head, down);

        let (head_travel_steps, head_travel_cm) = if down {
            let head_travel_cm =
                self.hardware_profile.head_travel_to_touch_cm + head_travel_beyond_paper_cm;
            let steps = self.hardware_profile.steps_for_cm_head(head_travel_cm);
            self.head_steps_down = steps.max(0);
            (steps, head_travel_cm)
        } else {
            // up by what it went down by: the settings can be others than those it was lowered with
            let steps = self.head_steps_down;
            let head_travel_cm = steps as f32 * self.hardware_profile.dist_per_step_head_cm;
            (steps, head_travel_cm)
        };

        for i in 0..head_travel_steps {
            let fraction = i as f32 / head_travel_steps as f32;
            let current_head_travel_cm = head_travel_cm * fraction;
            let speed_fraction_acc: f32 = current_head_travel_cm / acceleration_distance;
            let speed_fraction_decc: f32 =
                (head_travel_cm - current_head_travel_cm) / acceleration_distance;
            let speed_fraction = speed_fraction_acc.min(speed_fraction_decc).clamp(0.0, 1.0);

            let delay_nanos = speed_handler.get_delay_nanos(speed_fraction.clamp(0.0, 1.0)) as u32;
            self.executor.wait_axis(Axis::Head, delay_nanos);
            self.executor.step(Axis::Head);
            self.steps += 1;
        }

        self.head_down = down;
        self.publish();
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        if self.enabled == enabled {
            return;
        }

        self.executor.set_enabled(enabled);
        self.enabled = enabled;
        self.publish();
    }

    pub fn play_freq(&mut self, axis: &Axis, frequency: f32, duration_s: f32) {
        const SEC_NANOS: f64 = 1_000_000_000.0;

        let period_nanos = (SEC_NANOS / frequency as f64).round() as u64;
        let half_period_nanos = period_nanos / 2;
        // no half period: the frequency is negative, not a number or too high to step at
        if half_period_nanos == 0 || !duration_s.is_finite() {
            return;
        }

        let mut steps = ((SEC_NANOS * duration_s as f64) / half_period_nanos as f64).round() as u64;
        steps = steps.saturating_add(steps % 2);

        let mut forward = true;
        for _ in 0..steps {
            self.executor.set_dir(*axis, forward);
            forward = !forward;

            let wait_nanos = u32::try_from(half_period_nanos).unwrap_or(u32::MAX);
            self.executor.wait_axis(*axis, wait_nanos);
            self.executor.step(*axis);
        }
    }
}

impl<E: HardwareExecutor> Drop for Hardware<E> {
    fn drop(&mut self) {
        self.set_enabled(false);
    }
}
