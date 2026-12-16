#[cfg(test)]
mod test_circle {
    use std::f32::consts::PI;

    use rand::{rngs::StdRng, RngExt, SeedableRng};

    use crate::{
        traits::{fit::Alignment, ClosestPoint, Fit, Scale, Scale2D},
        Angle, BoundingBox, Circle, Path, Plottable, SampleSettings, LENGTH_TOLERANCE, V2,
    };

    #[test]
    fn circle_calculations() {
        let center = V2::new(-0.2, 2.0);
        let radius = 3.0;
        let c = Circle::new(center, radius);

        assert_eq!(c.area(), 9.0 * PI);
        assert_eq!(c.circumference(), 6.0 * PI);
    }

    #[test]
    fn circle_points() {
        let center = V2::new(1.0, 2.0);
        let radius = 1.0;
        let c = Circle::new_shape(center, radius);
        let sample_settings = SampleSettings::default();

        let points = c.points(sample_settings);
        assert!(points.len() > 50); // enough points
        for point in points.iter() {
            assert!((point.dist(center) - radius).abs() < LENGTH_TOLERANCE); // radius distance from center
        }
        assert_eq!(points.first().unwrap(), points.last().unwrap()); // is closed
    }

    #[test]
    fn scale() {
        let c = Circle::new(V2::new(1.0, 2.0), 3.0);
        let c_scaled = c.scale(2.0);
        assert_eq!(c_scaled.center, V2::new(2.0, 4.0));
        assert_eq!(c_scaled.radius, 6.0);
    }

    #[test]
    fn scale_shape() {
        let c = Circle::new_shape(V2::new(1.0, 2.0), 3.0);
        let c_scaled = c.scale(2.0);
        assert_eq!(c.length() * 2.0, c_scaled.length());

        let c_p = Path::new_shape_from(c.points(SampleSettings::default()));
        let c_scaled_p = Path::new_shape_from(c_scaled.points(SampleSettings::default()));
        assert!((c_p.length() * 2.0 - c_scaled_p.length()).abs() < 0.001);
    }

    #[test]
    fn scale_shape_2d() {
        let c = Circle::new_shape(V2::new(1.0, 2.0), 3.0);
        let mut c_scaled = c.scale_2d(V2::new(2.0, 3.0));

        match c_scaled {
            crate::Shape::Circle(_) => panic!("Expected Path, got circle {:?}", c_scaled),
            crate::Shape::Rect(_) => panic!("Expected Path, got rect {:?}", c_scaled),
            crate::Shape::Path(_) => {}
        }
        assert!(c.length() < c_scaled.length());

        c_scaled.scale_2d_mut(V2::new(1.0 / 2.0, 1.0 / 3.0)); // scale back to original
        assert!((c.length() - c_scaled.length()).abs() < 0.001);
    }

    #[test]
    fn normalize() {
        let c = Circle::new(V2::new(1.0, 2.0), 3.0);
        let target = crate::Rect::new(V2::new(0.0, 0.0), V2::new(1.0, 1.0));
        let normalized = c.fit_inside(target, Alignment::Center).unwrap();
        let normalized_bounds = normalized.bounding_box().unwrap();

        assert_eq!(normalized_bounds.bl(), V2::new(0.0, 0.0));
        assert_eq!(normalized_bounds.tr(), V2::new(1.0, 1.0));
    }

    #[test]
    fn closest_point() {
        let c = Circle::new(V2::new(1.0, 1.0), 1.0);

        let point = V2::new(1.0, 1.0);
        assert_eq!(
            c.closest_point(SampleSettings::default(), point),
            Some(V2::new(2.0, 1.0))
        );

        let point = V2::new(2.0, 1.0);
        assert_eq!(
            c.closest_point(SampleSettings::default(), point),
            Some(point)
        );

        let point = V2::new(2.0, 2.0);
        assert_eq!(
            c.closest_point(SampleSettings::default(), point),
            Some(V2::new(1.7071068, 1.7071068))
        );
    }

    #[test]
    fn intersection_tangent_containing() {
        let c1 = Circle::new(V2::new(1.0, 0.0), 1.0);
        let c2 = Circle::new(V2::new(2.0, 0.0), 2.0);

        println!("c1 {:?}", c1.intersections(&c2));
        println!("c2 {:?}", c2.intersections(&c1));

        assert_eq!(c1.intersections(&c2).len(), 1);
        assert_eq!(c2.intersections(&c1).len(), 1);
        assert_eq!(c1.intersections(&c2), vec![V2::new(0.0, 0.0)]);
        assert_eq!(c2.intersections(&c1), vec![V2::new(0.0, 0.0)]);
    }

    #[test]
    fn intersection_tangent() {
        let c1 = Circle::new(V2::new(0.0, 0.0), 1.0);
        let c2 = Circle::new(V2::new(2.0, 0.0), 1.0);

        assert_eq!(c1.intersections(&c2).len(), 1);
        assert_eq!(c2.intersections(&c1).len(), 1);
        assert_eq!(c1.intersections(&c2)[0], V2::new(1.0, 0.0));
        assert_eq!(c2.intersections(&c1)[0], V2::new(1.0, 0.0));
    }

    #[test]
    fn intersection_tangent_diagonal() {
        let c1 = Circle::new(V2::new(1.0, 1.0), 2.0_f32.sqrt());
        let c2 = Circle::new(V2::new(3.0, 3.0), 2.0_f32.sqrt());

        assert_eq!(c1.intersections(&c2).len(), 1);
        assert_eq!(c2.intersections(&c1).len(), 1);
        assert_eq!(c1.intersections(&c2)[0], V2::new(2.0, 2.0));
        assert_eq!(c2.intersections(&c1)[0], V2::new(2.0, 2.0));
    }

    #[test]
    fn intersection() {
        let c1 = Circle::new(V2::new(1.0, 1.0), 1.0);
        let c2 = Circle::new(V2::new(2.0, 1.0), 1.0);

        println!("c1 {:?}", c1.intersections(&c2));

        assert_eq!(c1.intersections(&c2).len(), 2);
        assert_eq!(c2.intersections(&c1).len(), 2);
        assert_eq!(c1.intersections(&c2)[0].x, 1.5);
        assert_eq!(c1.intersections(&c2)[1].x, 1.5);
        assert_eq!(c2.intersections(&c1)[0].x, 1.5);
        assert_eq!(c2.intersections(&c1)[1].x, 1.5);
    }

    #[test]
    fn points() {
        let c = Circle::new(V2::new(1.0, 1.0), 1.0);
        let start_point = V2::new(1.0, 5.0);
        let sample_settings = SampleSettings::default();

        let points = c.points(sample_settings);
        let points_from = c.points_from(start_point, sample_settings);

        assert_eq!(points.first().unwrap(), V2::new(2.0, 1.0));
        assert_eq!(points_from.first().unwrap(), V2::new(1.0, 2.0));
        assert_ne!(points, points_from)
    }

    #[test]
    fn point_at_arc_sector() {
        let c = Circle::new(V2::new(1.0, 1.0), 2.0);
        assert_eq!(c.point_at(Angle::quarter_rotation()), V2::new(1.0, 3.0));

        let arc = c.arc(
            Angle::zero(),
            Angle::quarter_rotation(),
            SampleSettings::new(10.0),
        );
        assert_eq!(*arc.first().unwrap(), V2::new(3.0, 1.0));
        assert!(arc.last().unwrap().dist(V2::new(1.0, 3.0)) < LENGTH_TOLERANCE);

        let sector = c.sector(
            Angle::zero(),
            Angle::quarter_rotation(),
            SampleSettings::new(10.0),
        );
        assert!(sector.is_closed());
        assert_eq!(*sector.first().unwrap(), c.center);
        assert!(sector.contains_point(V2::new(1.5, 1.5)));
        assert!(!sector.contains_point(V2::new(0.5, 0.5)));
    }

    #[test]
    fn fills_with_zero_pen_width_or_radius_are_the_outline() {
        let ss = SampleSettings::default();
        let c = Circle::new(V2::xy(1.0), 2.0);
        let dot = Circle::new(V2::xy(1.0), 0.0);
        for path in [
            c.filled_spiral(0.0, ss),
            c.filled_partially_towards_center(1.0, 0.0, ss),
            dot.filled_spiral(0.1, ss),
            dot.filled_partially_towards_center(1.0, 0.1, ss),
        ] {
            assert!(path.len() <= c.to_path(ss).len());
            assert!(path.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
        }
    }

    #[test]
    fn intersections_of_nearly_tangent_circles_are_on_both_circles() {
        let mut rng = StdRng::seed_from_u64(11);
        for i in 0..20_000 {
            // a small circle of 0.1 to 10 cm and one that is 1 to 50 cm bigger
            let small = 10f32.powf(rng.random_range(-1.0..1.0));
            let big = small + 10f32.powf(rng.random_range(0.0..1.7));
            // a hair less than touching from the outside (even) or more than touching from the inside (odd)
            let gap = 10f32.powf(rng.random_range(-8.0..-2.0));
            let dist = if i % 2 == 0 {
                (big + small) * (1.0 - gap)
            } else {
                (big - small) * (1.0 + gap)
            };
            let center = V2::new(rng.random_range(0.0..100.0), rng.random_range(0.0..100.0));
            let direction = Angle::from_rad(rng.random_range(0.0..2.0 * PI));
            let a = Circle::new(center, big);
            let b = Circle::new(center + V2::polar(direction, dist), small);

            for (first, second) in [(a, b), (b, a)] {
                for point in first.intersections(&second) {
                    let off = |circle: Circle| (point.dist(circle.center) - circle.radius).abs();
                    // NaN fails the comparison too
                    assert!(
                        off(a) < 0.01 && off(b) < 0.01,
                        "{point:?} of {a:?} and {b:?}"
                    );
                }
            }
        }
    }
}
