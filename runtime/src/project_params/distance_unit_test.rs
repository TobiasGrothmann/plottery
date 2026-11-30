#[cfg(test)]
mod tests {
    use crate::project_params::{Distance, DistanceUnit};

    #[test]
    fn converts_between_units() {
        let distance = Distance::from_mm(25.0);
        assert!((distance.cm() - 2.5).abs() < 1e-6);
        assert!((DistanceUnit::Meters.from_distance(distance) - 0.025).abs() < 1e-6);
        assert!((DistanceUnit::Meters.to_distance(0.5).cm() - 50.0).abs() < 1e-4);
        assert_eq!(
            DistanceUnit::Millimeters.text(Distance::from_cm(0.3)),
            "3mm"
        );
        assert_eq!(
            DistanceUnit::Centimeters.text(Distance::from_m(1.5)),
            "150cm"
        );
    }
}
