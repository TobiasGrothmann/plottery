use serde::{Deserialize, Serialize};

use super::distance::Distance;
use super::param_text::short_float;

/// Unit a `Distance` param is shown in. The value itself is stored in cm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DistanceUnit {
    Millimeters,
    #[default]
    Centimeters,
    Meters,
}

impl DistanceUnit {
    /// `mm` comes before `m`, so suffix matching finds `5mm` as millimeters.
    pub const ALL: [DistanceUnit; 3] = [
        DistanceUnit::Millimeters,
        DistanceUnit::Centimeters,
        DistanceUnit::Meters,
    ];

    pub fn short_name(&self) -> &'static str {
        match self {
            DistanceUnit::Millimeters => "mm",
            DistanceUnit::Centimeters => "cm",
            DistanceUnit::Meters => "m",
        }
    }

    fn cm_per_unit(&self) -> f32 {
        match self {
            DistanceUnit::Millimeters => 0.1,
            DistanceUnit::Centimeters => 1.0,
            DistanceUnit::Meters => 100.0,
        }
    }

    pub fn from_distance(&self, distance: Distance) -> f32 {
        distance.cm() / self.cm_per_unit()
    }

    pub fn to_distance(&self, value: f32) -> Distance {
        Distance::from_cm(value * self.cm_per_unit())
    }

    /// `distance` in this unit with its suffix, e.g. `5mm`.
    pub fn text(&self, distance: Distance) -> String {
        format!(
            "{}{}",
            short_float(self.from_distance(distance)),
            self.short_name()
        )
    }
}
