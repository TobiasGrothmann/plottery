use anyhow::Result;
use plottery_lib::V2;
use serde::{Deserialize, Serialize};

/// A normalized 2D curve for transfer functions and easing curves.
///
/// Both x and y values are in the range \[0.0, 1.0\].
///
/// # Usage
///
/// Use `sample(x)` to get the y-value at any x position:
///
/// ```
/// use plottery_runtime::Curve2DNorm;
///
/// let curve = Curve2DNorm::default();
/// let y = curve.sample(0.5);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Curve2DNorm {
    y_first: f32,
    points: Vec<V2>,
    y_last: f32,
}

impl Curve2DNorm {
    /// Values are clamped into 0..=1. Points on an edge or with NaN are left out, a NaN end is 0.
    pub fn new(y_first: f32, mut points: Vec<V2>, y_last: f32) -> Self {
        let end = |y: f32| if y.is_nan() { 0.0 } else { y.clamp(0.0, 1.0) };
        let (y_first, y_last) = (end(y_first), end(y_last));

        for point in &mut points {
            point.x = point.x.clamp(0.0, 1.0);
            point.y = point.y.clamp(0.0, 1.0);
        }

        points.sort_by(|a, b| a.x.total_cmp(&b.x));
        // the comparisons are false for a NaN x too
        points.retain(|p| p.x > 0.0 && p.x < 1.0 && !p.y.is_nan());

        Self {
            y_first,
            points,
            y_last,
        }
    }

    pub fn iter_points(&self) -> impl Iterator<Item = V2> + '_ {
        std::iter::once(V2::new(0.0, self.y_first))
            .chain(self.points.iter().copied())
            .chain(std::iter::once(V2::new(1.0, self.y_last)))
    }

    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> usize {
        self.points.len() + 2
    }

    /// Sample the curve at position x.
    ///
    /// Returns the y-value at the given x position using linear interpolation.
    /// Input x is clamped to \[0.0, 1.0\].
    pub fn sample(&self, x: f32) -> f32 {
        let x = x.clamp(0.0, 1.0);

        let mut prev_x = 0.0;
        let mut prev_y = self.y_first;

        for point in self.iter_points().skip(1) {
            if x <= point.x {
                // a point on the left edge leaves a segment without width
                if point.x <= prev_x {
                    return prev_y;
                }
                let t = (x - prev_x) / (point.x - prev_x);
                return prev_y + (point.y - prev_y) * t;
            }
            prev_x = point.x;
            prev_y = point.y;
        }

        self.y_last
    }

    pub fn add_point(&mut self, point: V2) -> Result<()> {
        let clamped = V2::new(point.x.clamp(0.0, 1.0), point.y.clamp(0.0, 1.0));

        // written so that a NaN x is an error too
        if !(clamped.x > 0.0 && clamped.x < 1.0) {
            return Err(anyhow::anyhow!(
                "Cannot add point at x={}, must be in range (0.0, 1.0)",
                clamped.x
            ));
        }
        if clamped.y.is_nan() {
            return Err(anyhow::anyhow!("Cannot add point at y=NaN"));
        }

        let index = self
            .points
            .binary_search_by(|p| p.x.total_cmp(&clamped.x))
            .unwrap_or_else(|i| i);
        self.points.insert(index, clamped);
        Ok(())
    }

    pub fn remove_point_at(&mut self, index: usize) -> Result<()> {
        if index == 0 || index >= self.len() - 1 {
            return Err(anyhow::anyhow!(
                "Cannot remove point at index {} (of {}), endpoints are not removable",
                index,
                self.len()
            ));
        }
        self.points.remove(index - 1);
        Ok(())
    }

    /// Moves an end to `y`, clamped into 0..=1. NaN leaves it where it is.
    pub fn update_endpoint(&mut self, is_first: bool, y: f32) {
        if y.is_nan() {
            return;
        }
        if is_first {
            self.y_first = y.clamp(0.0, 1.0);
        } else {
            self.y_last = y.clamp(0.0, 1.0);
        }
    }

    pub fn update_point_norm(&mut self, index: usize, new_loc_norm: V2) -> Result<()> {
        if index >= self.points.len() {
            return Err(anyhow::anyhow!("Point index {} out of bounds", index));
        }
        if new_loc_norm.x.is_nan() || new_loc_norm.y.is_nan() {
            return Err(anyhow::anyhow!("Cannot move point {} to NaN", index));
        }

        let x_min = if index == 0 {
            0.0
        } else {
            self.points[index - 1].x
        };
        let x_max = if index == self.points.len() - 1 {
            1.0
        } else {
            self.points[index + 1].x
        };

        self.points[index] = new_loc_norm.clamp(V2::new(x_min, 0.0), V2::new(x_max, 1.0));

        Ok(())
    }
}

impl Default for Curve2DNorm {
    fn default() -> Self {
        Self {
            y_first: 0.0,
            y_last: 1.0,
            points: vec![],
        }
    }
}
