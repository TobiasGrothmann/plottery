use std::fmt;

use serde::{Deserialize, Serialize};

/// A length on the sheet. The editor shows it in mm, cm or m, code reads it in cm.
///
/// ```
/// # use plottery_runtime::Distance;
/// let pen = Distance::from_mm(3.0);
/// assert!((pen.cm() - 0.3).abs() < 1e-6);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default, Serialize, Deserialize)]
pub struct Distance {
    cm: f32,
}

impl Distance {
    pub fn from_cm(cm: f32) -> Self {
        Self { cm }
    }

    pub fn from_mm(mm: f32) -> Self {
        Self::from_cm(mm / 10.0)
    }

    pub fn from_m(m: f32) -> Self {
        Self::from_cm(m * 100.0)
    }

    /// In cm, plottery's drawing unit.
    pub fn cm(&self) -> f32 {
        self.cm
    }

    pub fn mm(&self) -> f32 {
        self.cm * 10.0
    }

    pub fn m(&self) -> f32 {
        self.cm / 100.0
    }
}

impl fmt::Display for Distance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}cm", self.cm)
    }
}
