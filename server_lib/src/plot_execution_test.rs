#[cfg(test)]
mod tests {
    use plottery_lib::{Path, SampleSettings, Shape, V2};

    use crate::{
        hardware::{Hardware, HardwareExecutor},
        pins::HARDWARE_CONSTS,
        plot_execution::{plot_shape, travel_to},
        plot_settings::PlotSettings,
        Axis,
    };

    /// Remembers the shortest wait before a step.
    struct WaitRecorder {
        shortest_nanos: u32,
    }

    impl HardwareExecutor for WaitRecorder {
        fn set_dir(&mut self, _axis: Axis, _forward: bool) {}
        fn step(&mut self, _axis: Axis) {}
        fn wait_axis(&mut self, _axis: Axis, delay_nanos: u32) {
            self.shortest_nanos = self.shortest_nanos.min(delay_nanos);
        }
        fn wait_xy(&mut self, delay_nanos: u32) {
            self.shortest_nanos = self.shortest_nanos.min(delay_nanos);
        }
        fn set_enabled(&mut self, _enabled: bool) {}
    }

    /// The shortest wait before a step when a corner is plotted and the machine returns.
    fn shortest_wait_nanos(plot_settings: &PlotSettings) -> u32 {
        let corner = Shape::Path(Path::new_from([
            V2::new(1.0, 1.0),
            V2::new(2.0, 1.0),
            V2::new(2.0, 2.0),
        ]));
        let mut hardware = Hardware::new(
            HARDWARE_CONSTS.hardware_profile,
            WaitRecorder {
                shortest_nanos: u32::MAX,
            },
        );
        plot_shape(
            &mut hardware,
            &corner,
            SampleSettings::default(),
            plot_settings,
        );
        travel_to(&mut hardware, V2::zero(), plot_settings);
        hardware.executor().shortest_nanos
    }

    #[test]
    fn plot_with_a_nan_setting_waits_before_every_step() {
        assert!(shortest_wait_nanos(&PlotSettings::default()) > 0);

        // the editor's fields take "nan", and nothing checks the settings of a task
        type Setter = fn(&mut PlotSettings);
        let settings: [(&str, Setter); 5] = [
            ("corner slowdown power", |s| {
                s.corner_slowdown_power = f32::NAN
            }),
            ("draw acceleration distance", |s| {
                s.speed_draw.acceleration_distance = f32::NAN
            }),
            ("travel acceleration distance", |s| {
                s.speed_travel.acceleration_distance = f32::NAN
            }),
            ("head down acceleration distance", |s| {
                s.speed_head_down.acceleration_distance = f32::NAN
            }),
            ("head up acceleration distance", |s| {
                s.speed_head_up.acceleration_distance = f32::NAN
            }),
        ];
        let without_wait: Vec<&str> = settings
            .iter()
            .filter(|(_, set)| {
                let mut plot_settings = PlotSettings::default();
                set(&mut plot_settings);
                shortest_wait_nanos(&plot_settings) == 0
            })
            .map(|(name, _)| *name)
            .collect();
        assert!(
            without_wait.is_empty(),
            "steps without a wait when this setting is NaN: {without_wait:?}"
        );
    }
}
