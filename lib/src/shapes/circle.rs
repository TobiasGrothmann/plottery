use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

use super::containment::contains_shape_by_variant;
use super::segments::{segment_touches_circle, segments};
use crate::{
    traits::{bounds_may_touch, ClosestPoint, Mirror, Scale, Translate},
    Angle, BoundingBox, Containment, Path, Plottable, Rect, Rotate, Rotate90, SampleSettings,
    Shape, AREA_TOLERANCE, LENGTH_TOLERANCE, V2,
};

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
pub struct Circle {
    pub center: V2,
    pub radius: f32,
}

impl Circle {
    pub fn new(center: V2, radius: f32) -> Self {
        Self { center, radius }
    }
    fn map_center(&self, f: impl Fn(V2) -> V2) -> Self {
        Self::new(f(self.center), self.radius)
    }
    pub fn new_shape(center: V2, radius: f32) -> Shape {
        Shape::Circle(Self { center, radius })
    }

    pub fn area(&self) -> f32 {
        self.radius.powi(2) * PI
    }
    pub fn circumference(&self) -> f32 {
        self.radius * 2.0 * PI
    }

    pub fn intersections(&self, other: &Circle) -> Vec<V2> {
        let delta = other.center - self.center;
        let dist = delta.length();
        let radius_sum = self.radius + other.radius;
        let radius_difference = (self.radius - other.radius).abs();

        // circles are far apart
        if dist > radius_sum {
            return vec![];
        }
        // one circle is contained in the other
        if dist < radius_difference {
            return vec![];
        }
        // circles are the same
        if dist <= LENGTH_TOLERANCE && radius_difference <= LENGTH_TOLERANCE {
            return vec![];
        }
        // circles are tangent
        if (dist - radius_sum).abs() <= LENGTH_TOLERANCE {
            return vec![self.center + V2::polar(delta.angle(), self.radius)];
        }
        // circles are tangent (one inside the other)
        if (dist - radius_difference).abs() <= LENGTH_TOLERANCE {
            if self.radius > other.radius {
                return vec![self.center + V2::polar(delta.angle(), self.radius)];
            } else {
                return vec![
                    other.center
                        + V2::polar(delta.angle() + Angle::from_rotations(0.5), other.radius),
                ];
            }
        }

        // regular two intersections, in f64: for nearly tangent circles the difference of the squares is all rounding in f32
        let (radius, other_radius) = (self.radius as f64, other.radius as f64);
        let (center_x, center_y) = (self.center.x as f64, self.center.y as f64);
        let (delta_x, delta_y) = (
            other.center.x as f64 - center_x,
            other.center.y as f64 - center_y,
        );
        let dist = delta_x.hypot(delta_y);
        // along the line of the centers to the chord, and half the chord across it
        let a = (radius.powi(2) - other_radius.powi(2) + dist.powi(2)) / (2.0 * dist);
        let h = (radius.powi(2) - a.powi(2)).max(0.0).sqrt();
        let (x2, y2) = (center_x + delta_x * a / dist, center_y + delta_y * a / dist);
        let (rx, ry) = (-delta_y * (h / dist), delta_x * (h / dist));
        vec![
            V2::new((x2 + rx) as f32, (y2 + ry) as f32),
            V2::new((x2 - rx) as f32, (y2 - ry) as f32),
        ]
    }

    /// Point on the circle at `angle`.
    pub fn point_at(&self, angle: Angle) -> V2 {
        self.center + V2::polar(angle, self.radius)
    }

    /// Arc on the circle from `from` to `to`.
    #[must_use]
    pub fn arc(&self, from: Angle, to: Angle, sample_settings: SampleSettings) -> Path {
        Path::arc(from, to, self.center, self.radius, sample_settings)
    }

    /// Closed wedge between the center and the arc from `from` to `to`.
    #[must_use]
    pub fn sector(&self, from: Angle, to: Angle, sample_settings: SampleSettings) -> Path {
        std::iter::once(self.center)
            .chain(self.arc(from, to, sample_settings))
            .chain(std::iter::once(self.center))
            .collect()
    }

    fn points_from_angle(&self, start_angle: Angle, sample_settings: SampleSettings) -> Vec<V2> {
        let num_samples = sample_settings
            .num_points_for_length(self.circumference())
            .max(8);
        let angle_per_step = 2.0 * PI / num_samples as f32;
        (0..num_samples + 1)
            .map(|i| self.point_at(Angle::from_rad(i as f32 * angle_per_step) + start_angle))
            .collect()
    }

    /// Path to draw a circle with a given thickness
    /// It creates a spiraling path from the circle's radius towards the center with a given `thickness`
    pub fn filled_partially_towards_center(
        &self,
        mut thickness: f32,
        pen_width: f32,
        sample_settings: SampleSettings,
    ) -> super::Path {
        thickness = thickness.min(self.radius - pen_width * 0.5);
        if pen_width <= LENGTH_TOLERANCE || thickness <= LENGTH_TOLERANCE {
            return Path::new_from(self.points_from_angle(Angle::zero(), sample_settings));
        }
        let num_rotations = thickness / pen_width;
        let resolution = sample_settings
            .num_points_for_length(self.circumference())
            .max(8);

        let outside = (0..resolution + 1).map(|i| {
            let rot = i as f32 / resolution as f32;
            let angle = Angle::from_rotations(rot);
            self.point_at(angle)
        });

        let mut last_angle = Angle::zero();
        let outside_and_spiral: Vec<V2> = outside
            .chain(
                (1..(resolution as f32 * num_rotations - 1.0).round() as i32).map(|i| {
                    let angle = Angle::from_rotations(i as f32 / resolution as f32);
                    let factor = i as f32 / (num_rotations * resolution as f32);
                    let radius = self.radius - thickness * factor;
                    last_angle = angle;
                    self.center + V2::polar(angle, radius)
                }),
            )
            .collect();

        let inside = (0..resolution + 1).map(|i| {
            let rot = i as f32 / resolution as f32;
            let angle = Angle::from_rotations(rot);
            self.center + V2::polar(last_angle + angle, self.radius - thickness)
        });

        outside_and_spiral.into_iter().chain(inside).collect()
    }

    /// A spiral from the circle's outline to its center, filling it like [`Circle::filled_partially_towards_center`].
    pub fn filled_spiral(&self, pen_width: f32, sample_settings: SampleSettings) -> super::Path {
        if pen_width <= LENGTH_TOLERANCE || self.radius <= pen_width * 0.5 {
            return Path::new_from(self.points_from_angle(Angle::zero(), sample_settings));
        }

        let thickness = self.radius - 0.005;
        let num_rotations = thickness / pen_width;
        let resolution = sample_settings
            .num_points_for_length(self.circumference())
            .max(8);

        let outside = (0..resolution + 1).map(|i| {
            let rot = i as f32 / resolution as f32;
            let angle = Angle::from_rotations(rot);
            self.point_at(angle)
        });

        outside
            .chain(
                (1..(resolution as f32 * num_rotations - 1.0).round() as i32).map(|i| {
                    let angle = Angle::from_rotations(i as f32 / resolution as f32);
                    let factor = i as f32 / (num_rotations * resolution as f32);
                    let radius = self.radius - thickness * factor;
                    self.center + V2::polar(angle, radius)
                }),
            )
            .collect()
    }

    /// Path to draw a circle's outer border and criss cross filling
    pub fn filled_criss_cross(
        &self,
        pen_width: f32,
        sample_settings: SampleSettings,
    ) -> super::Path {
        if pen_width <= LENGTH_TOLERANCE || self.radius <= pen_width * 0.5 {
            return Path::new_from(self.points_from_angle(Angle::down_cw(), sample_settings));
        }

        let smaller_inner = Circle::new(self.center, self.radius - pen_width);
        let filling = smaller_inner.criss_cross_filling(pen_width);

        Path::new_from(
            self.points_from_angle(Angle::down_cw(), sample_settings)
                .into_iter()
                .chain(filling),
        )
    }

    fn criss_cross_filling(&self, pen_width: f32) -> Vec<V2> {
        let diameter = self.radius * 2.0;
        if diameter <= pen_width * 0.05 {
            return Vec::new();
        }

        let num_lines = (diameter / pen_width).ceil() as usize;
        let height_per_line = diameter / num_lines as f32;

        let mut points = Vec::with_capacity((num_lines + 1) * 2);
        for i in 0..(num_lines + 1) {
            let y = self.center.y - self.radius + i as f32 * height_per_line;

            if let Some((left, right)) = self.horizontal_line_intersections(y) {
                if i % 2 == 0 {
                    points.push(left);
                    points.push(right);
                } else {
                    points.push(right);
                    points.push(left);
                }
            }
        }

        points
    }

    pub fn horizontal_line_intersections(&self, y: f32) -> Option<(V2, V2)> {
        let dy = y - self.center.y;
        let dx_squared = self.radius.powi(2) - dy.powi(2);

        if dx_squared < -AREA_TOLERANCE {
            return None;
        }

        let dx = dx_squared.max(0.0).sqrt();
        let left = V2::new(self.center.x - dx, y);
        let right = V2::new(self.center.x + dx, y);
        Some((left, right))
    }

    pub fn intersects_circle(&self, other: &Circle) -> bool {
        let center_dist = self.center.dist(other.center);
        let radius_sum = self.radius + other.radius;
        let radius_diff = (self.radius - other.radius).abs();

        center_dist <= radius_sum && center_dist >= radius_diff
    }

    pub fn intersects_rect(&self, other: &Rect) -> bool {
        other.intersects_circle(self)
    }

    pub fn intersects_path(&self, other: &Path) -> bool {
        other.intersects_circle(self)
    }

    pub fn contains_circle(&self, other: &Circle) -> Containment {
        let center_dist = self.center.dist(other.center);

        if center_dist + other.radius <= self.radius {
            return Containment::Full;
        }

        if center_dist <= self.radius + other.radius {
            return Containment::Partial;
        }

        Containment::None
    }

    pub fn contains_rect(&self, other: &Rect) -> Containment {
        let rect_points = [other.bl(), other.tl(), other.tr(), other.br()];

        if rect_points
            .iter()
            .all(|point| point.dist_squared(self.center) <= self.radius.powi(2))
        {
            return Containment::Full;
        }

        if self.intersects_rect(other)
            || rect_points
                .iter()
                .any(|point| point.dist_squared(self.center) <= self.radius.powi(2))
            || other.contains_point(self.center)
        {
            return Containment::Partial;
        }

        Containment::None
    }

    pub fn contains_path(&self, other: &Path) -> Containment {
        if !bounds_may_touch(self, other) {
            return Containment::None;
        }
        let other_points_closed = other.points_closed();

        let radius_squared = self.radius.powi(2);
        if other_points_closed
            .iter()
            .all(|point| point.dist_squared(self.center) <= radius_squared)
        {
            return Containment::Full;
        }

        if other_points_closed
            .iter()
            .any(|point| point.dist_squared(self.center) <= radius_squared)
            || Path::contains_point_or_on_boundary_in_closed_points(
                other_points_closed.as_ref(),
                self.center,
            )
        {
            return Containment::Partial;
        }

        if segments(&other_points_closed).any(|segment| segment_touches_circle(segment, self)) {
            return Containment::Partial;
        }

        Containment::None
    }

    contains_shape_by_variant!();
}

impl Plottable for Circle {
    fn points(&self, sample_settings: SampleSettings) -> Vec<V2> {
        self.points_from_angle(Angle::zero(), sample_settings)
    }

    fn points_from(
        &self,
        current_drawing_head_pos: V2,
        sample_settings: SampleSettings,
    ) -> Vec<V2> {
        if self.center == current_drawing_head_pos {
            return self.points_from_angle(Angle::zero(), sample_settings);
        }
        let start_angle = (current_drawing_head_pos - self.center).angle();
        self.points_from_angle(start_angle, sample_settings)
    }

    fn length(&self) -> f32 {
        self.circumference()
    }

    fn is_closed(&self) -> bool {
        true
    }

    fn contains_point(&self, point: V2) -> bool {
        point.dist(self.center) <= self.radius
    }

    fn reduce_points(&self, _aggression_factor: f32) -> Self {
        *self
    }
}

impl Rotate for Circle {
    fn rotate(&self, angle: Angle) -> Self {
        self.map_center(|c| c.rotate(angle))
    }
}

impl Rotate90 for Circle {
    fn rotate_90(&self) -> Self {
        self.map_center(|c| c.rotate_90())
    }
    fn rotate_180(&self) -> Self {
        self.map_center(|c| c.rotate_180())
    }
    fn rotate_270(&self) -> Self {
        self.map_center(|c| c.rotate_270())
    }
    // around a pivot the center turns like a point: the default rounds differently for a half turn
    fn rotate_90_around(&self, pivot: V2) -> Self {
        self.map_center(|c| c.rotate_90_around(pivot))
    }
    fn rotate_180_around(&self, pivot: V2) -> Self {
        self.map_center(|c| c.rotate_180_around(pivot))
    }
    fn rotate_270_around(&self, pivot: V2) -> Self {
        self.map_center(|c| c.rotate_270_around(pivot))
    }
}

impl Translate for Circle {
    fn translate(&self, dist: V2) -> Self {
        self.map_center(|c| c + dist)
    }
}

impl Scale for Circle {
    fn scale(&self, scale: f32) -> Self {
        // a negative factor mirrors the circle through the origin, its radius stays positive
        Circle::new(self.center * scale, self.radius * scale.abs())
    }
}

impl Mirror for Circle {
    fn mirror_x(&self) -> Self {
        self.map_center(|c| c.mirror_x())
    }
    fn mirror_y(&self) -> Self {
        self.map_center(|c| c.mirror_y())
    }
}

impl BoundingBox for Circle {
    fn bounding_box(&self) -> Option<Rect> {
        let min = self.center - V2::xy(self.radius);
        let max = self.center + V2::xy(self.radius);
        Some(Rect::new(min, max))
    }
}

impl ClosestPoint for Circle {
    fn closest_point(&self, _: SampleSettings, point: V2) -> Option<V2> {
        let direction = point - self.center;
        if direction == V2::zero() {
            // point is at the center
            return Some(self.center + V2::new(self.radius, 0.0));
        }
        Some(self.center + direction.normalize_to(self.radius))
    }
}

#[cfg(kani)]
#[path = "circle_kani.rs"]
mod kani_proofs;
