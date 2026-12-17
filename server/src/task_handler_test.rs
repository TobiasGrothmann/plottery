#[cfg(test)]
mod tests {
    use std::{
        sync::{atomic::AtomicBool, Arc, Mutex},
        thread::sleep,
        time::{Duration, Instant},
    };

    use plottery_lib::{Layer, SampleSettings};
    use plottery_server_lib::{plot_settings::PlotSettings, task::Task, Telemetry};
    use tokio::sync::mpsc::channel;

    use crate::{job::JobState, task_handler::start_server};

    /// Waits for the head to arrive up or down and returns all steps taken until then.
    fn steps_once_head_is(down: bool, telemetry: &Telemetry) -> u64 {
        let deadline = Instant::now() + Duration::from_secs(30);
        while telemetry.read().head_down != down {
            assert!(Instant::now() < deadline, "the head did not move");
            sleep(Duration::from_millis(5));
        }
        telemetry.read().steps
    }

    /// Runs on the real step timing, about a second.
    #[test]
    fn plot_lifts_a_head_put_down_by_hand_as_far_as_it_went_down() {
        let (sender, receiver) = channel(4);
        let telemetry = Arc::new(Telemetry::default());
        let job = Arc::new(Mutex::new(JobState::new(0)));
        start_server(
            receiver,
            telemetry.clone(),
            job,
            Arc::new(AtomicBool::new(false)),
        )
        .unwrap();

        sender.blocking_send(Task::SetHead(true)).unwrap();
        let lowered = steps_once_head_is(true, &telemetry);

        // nothing to draw, so the only steps of this plot lift the head
        let plot_settings = PlotSettings {
            head_travel_beyond_paper_cm: 0.1,
            ..PlotSettings::default()
        };
        let plot = Task::Plot {
            layer: Layer::new(),
            sample_settings: SampleSettings::default(),
            plot_settings,
        };
        sender.blocking_send(plot).unwrap();
        let lifted = steps_once_head_is(false, &telemetry) - lowered;

        assert_eq!(lifted, lowered);
    }
}
