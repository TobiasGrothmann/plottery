#[cfg(test)]
mod tests {
    use crate::acceleration::speed_delay_handler::SpeedDelayHandler;

    #[test]
    fn delay_is_between_those_of_both_speeds_for_every_fraction() {
        let handler = SpeedDelayHandler::new(1.0, 4.0, 0.001);
        let slowest = handler.get_delay_nanos(0.0);
        let fastest = handler.get_delay_nanos(1.0);
        for fraction in [-1.0, 0.5, 2.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN] {
            let delay = handler.get_delay_nanos(fraction);
            assert!(
                (fastest..=slowest).contains(&delay),
                "speed fraction {fraction} gives a delay of {delay} ns"
            );
        }
    }
}
