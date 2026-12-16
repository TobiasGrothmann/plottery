#[cfg(test)]
mod test_line {
    #[cfg(test)]
    mod tests {
        use std::f32::consts::PI;

        use rand::{rngs::StdRng, RngExt, SeedableRng};

        use crate::{Angle, Line, LineIntersection, PointLineRelation, V2};

        #[test]
        fn point_relation() {
            let line = Line::new(V2::new(0.0, 0.0), V2::new(5.0, 5.0));

            let point_on_line = V2::new(3.0, 3.0);
            assert_eq!(
                line.point_relation(point_on_line),
                PointLineRelation::OnLine
            );

            let point_left = V2::new(-1.0, 2.0);
            assert_eq!(line.point_relation(point_left), PointLineRelation::Left);

            let point_right = V2::new(6.0, 3.0);
            assert_eq!(line.point_relation(point_right), PointLineRelation::Right);
        }

        #[test]
        fn intersection() {
            // non-parallel lines with intersection
            let line1 = Line::new(V2::new(0.0, 0.0), V2::new(5.0, 5.0));
            let line2 = Line::new(V2::new(0.0, 5.0), V2::new(5.0, 0.0));
            assert_eq!(
                line1.intersection(line2),
                LineIntersection::Intersection(V2 { x: 2.5, y: 2.5 })
            );
        }

        #[test]
        fn intersection_colinear() {
            // colinear lines with no intersection
            let line1 = Line::new(V2::new(0.0, 0.0), V2::new(5.0, 5.0));
            let line2 = Line::new(V2::new(6.0, 6.0), V2::new(8.0, 8.0));
            assert_eq!(line1.intersection(line2), LineIntersection::NoIntersection);
        }

        #[test]
        fn intersection_lines_intersect_outside() {
            // lines without intersection
            let line1 = Line::new(V2::new(0.0, 0.0), V2::new(1.0, 1.0));
            let line2 = Line::new(V2::new(3.5, 0.0), V2::new(0.0, 3.5));
            assert_eq!(line1.intersection(line2), LineIntersection::NoIntersection);

            let line1 = Line::new(V2::new(0.0, 0.0), V2::new(1.0, 0.0));
            let line2 = Line::new(V2::new(1.0, -1.0), V2::new(3.0, 1.0));
            assert_eq!(line1.intersection(line2), LineIntersection::NoIntersection);

            let line1 = Line::new(V2::new(5.0, 5.0), V2::new(5.0, -3.0));
            let line2 = Line::new(V2::new(4.0, -7.0), V2::new(6.0, -5.0));
            assert_eq!(line1.intersection(line2), LineIntersection::NoIntersection);
        }

        #[test]
        fn intersection_lines_end_to_end() {
            // lines end to end
            let line1 = Line::new(V2::new(0.0, 0.0), V2::new(1.0, 1.0));
            let line2 = Line::new(V2::new(1.0, 1.0), V2::new(2.0, 2.0));
            assert_eq!(
                line1.intersection(line2),
                LineIntersection::Intersection(line1.to)
            );
        }

        #[test]
        fn intersection_lines_t() {
            // lines in a T formation
            let line1 = Line::new(V2::new(0.0, 0.0), V2::new(1.0, 0.0));
            let line2 = Line::new(V2::new(1.0, 1.0), V2::new(1.0, -1.0));
            assert_eq!(
                line1.intersection(line2),
                LineIntersection::Intersection(line1.to)
            );
        }

        #[test]
        fn intersection_lines_t_2() {
            // lines in a diagonal T formation
            let line1 = Line::new(V2::new(1.0, 1.0), V2::new(0.0, 0.0));
            let line2 = Line::new(V2::new(0.0, 2.0), V2::new(2.0, 0.0));
            assert_eq!(
                line1.intersection(line2),
                LineIntersection::Intersection(line1.from)
            );
        }

        #[test]
        fn intersection_inf_lines() {
            // non-parallel lines with intersection
            let line1 = Line::new(V2::xy(0.0), V2::xy(1.0));
            let line2 = Line::new(V2::new(0.0, 5.0), V2::new(1.0, 4.0));
            assert_eq!(
                line1.intersection_as_inf_lines(&line2),
                LineIntersection::Intersection(V2 { x: 2.5, y: 2.5 })
            );
        }

        #[test]
        fn intersection_inf_lines_parallel() {
            // parallel lines
            let line1 = Line::new(V2::xy(0.0), V2::xy(1.0));
            let line2 = Line::new(V2::new(0.0, -1.0), V2::new(1.0, 0.0));
            assert_eq!(
                line1.intersection_as_inf_lines(&line2),
                LineIntersection::NoIntersection
            );
        }

        #[test]
        fn intersection_inf_lines_colinear() {
            // colinear lines
            let line1 = Line::new(V2::xy(0.0), V2::xy(1.0));
            let line2 = Line::new(V2::xy(5.0), V2::xy(4.0));
            assert_eq!(
                line1.intersection_as_inf_lines(&line2),
                LineIntersection::NoIntersection
            );
        }

        #[test]
        fn closest_point() {
            let line = Line::new(V2::new(0.0, 0.0), V2::new(3.0, 3.0));

            let point = V2::new(3.0, 3.0);
            assert_eq!(line.closest_point(point), point);

            let point = V2::new(5.0, 5.0);
            assert_eq!(line.closest_point(point), line.to.clone());

            let point = V2::new(1.5, 1.5);
            assert_eq!(line.closest_point(point), point);

            let point = V2::new(0.0, 3.0);
            assert_eq!(line.closest_point(point), V2::new(1.5, 1.5));

            let point = V2::new(3.0, 0.0);
            assert_eq!(line.closest_point(point), V2::new(1.5, 1.5));

            let point = V2::new(100.0, 0.0);
            assert_eq!(line.closest_point(point), V2::new(3.0, 3.0));

            let point = V2::new(0.0, 5.0);
            assert_eq!(line.closest_point(point), V2::new(2.5, 2.5));

            let point = V2::new(5.0, 0.0);
            assert_eq!(line.closest_point(point), V2::new(2.5, 2.5));
        }

        #[test]
        fn closest_point_line_points_coincident() {
            // special case where line starts and ends at the same point
            let line = Line::new(V2::new(0.0, 0.0), V2::new(0.0, 0.0));

            let point = V2::new(1.0, 1.0);
            assert_eq!(line.closest_point(point), V2::new(0.0, 0.0));
        }

        #[test]
        fn project() {
            let line = Line::new(V2::new(0.0, 1.0), V2::new(1.0, 2.0));

            let point = V2::new(0.0, 2.0);
            assert_eq!(line.project(point), V2::new(0.5, 1.5));
        }

        #[test]
        fn contains_point_on_segment() {
            let line = Line::new(V2::new(0.0, 0.0), V2::new(2.0, 2.0));

            assert!(line.contains_point_on_segment(V2::new(1.0, 1.0)));
            assert!(line.contains_point_on_segment(V2::new(0.0, 0.0)));
            assert!(line.contains_point_on_segment(V2::new(2.0, 2.0)));

            assert!(!line.contains_point_on_segment(V2::new(3.0, 3.0)));
            assert!(!line.contains_point_on_segment(V2::new(1.0, 1.2)));
        }

        #[test]
        fn intersect_multiple_sorted() {
            let a = Line::new(V2::new(0.0, 0.0), V2::new(1.0, 1.0));

            let i1 = Line::new(V2::new(0.0, 0.25), V2::new(1.0, 0.25));
            let i2 = Line::new(V2::new(0.0, 0.5), V2::new(1.0, 0.5));
            let i3 = Line::new(V2::new(0.0, 0.75), V2::new(1.0, 0.75));

            let order1 = vec![i1, i2, i3];
            let order2 = vec![i1, i3, i2];
            let order3 = vec![i2, i1, i3];
            let order4 = vec![i2, i3, i1];
            let order5 = vec![i3, i1, i2];
            let order6 = vec![i3, i2, i1];

            for order in [order1, order2, order3, order4, order5, order6] {
                let r = a.intersect_multiple_sorted_by_dist(&order);
                assert_eq!(r.len(), 3);
                assert_eq!(r[0], V2::xy(0.25));
                assert_eq!(r[1], V2::xy(0.5));
                assert_eq!(r[2], V2::xy(0.75));
            }
        }

        /// Where the lines through two segments cross, computed in `f64`.
        fn crossing_f64(a: Line, b: Line) -> (f64, f64) {
            let f = |v: V2| (f64::from(v.x), f64::from(v.y));
            let (p, q) = (f(a.from), f(b.from));
            let r = (f(a.to).0 - p.0, f(a.to).1 - p.1);
            let s = (f(b.to).0 - q.0, f(b.to).1 - q.1);
            let t = ((q.0 - p.0) * s.1 - (q.1 - p.1) * s.0) / (r.0 * s.1 - r.1 * s.0);
            (p.0 + t * r.0, p.1 + t * r.1)
        }

        #[test]
        fn intersection_of_short_segments_anywhere_on_the_paper() {
            let mut rng = StdRng::seed_from_u64(7);
            // 0.02 cm is the segment length of curves at the default 50 points per cm
            for (origin, length) in [(0.0, 0.02), (20.0, 0.02), (100.0, 0.02), (100.0, 0.2)] {
                for _ in 0..2000 {
                    // two segments through `point`, both crossing in their middle 60 %
                    let point = V2::new(
                        origin + rng.random_range(0.0..5.0),
                        origin + rng.random_range(0.0..5.0),
                    );
                    let angle = rng.random_range(0.0..PI);
                    let [a, b] = [angle, angle + rng.random_range(0.3..PI - 0.3)].map(|angle| {
                        let along = V2::polar(Angle::from_rad(angle), length);
                        let before = rng.random_range(0.2..0.8);
                        Line::new(point - along * before, point + along * (1.0 - before))
                    });

                    let LineIntersection::Intersection(found) = a.intersection(b) else {
                        panic!("missed the crossing of {a:?} and {b:?}");
                    };
                    let (x, y) = crossing_f64(a, b);
                    let error = (f64::from(found.x) - x).hypot(f64::from(found.y) - y);
                    assert!(
                        error < 1e-4,
                        "{found:?} is {error} cm from the crossing of {a:?} and {b:?}"
                    );
                }
            }
        }
    }

    mod traits {
        use crate::{
            Angle, BoundingBox, Layer, Line, Path, Plottable, Rect, Rotate, SampleSettings,
            Translate, LENGTH_TOLERANCE, V2,
        };

        #[test]
        fn helpers() {
            let line = Line::new(V2::new(0.0, 0.0), V2::new(4.0, 0.0));
            assert_eq!(line.length(), 4.0);
            assert_eq!(line.point_at(0.25), V2::new(1.0, 0.0));
            assert_eq!(line.normal_right(), V2::new(0.0, -1.0));
            assert_eq!(line.offset_left(2.0).from, V2::new(0.0, 2.0));
        }

        #[test]
        fn transforms() {
            let line = Line::new(V2::new(1.0, 0.0), V2::new(2.0, 0.0));
            assert_eq!(line.translate(V2::new(0.0, 1.0)).to, V2::new(2.0, 1.0));

            let rotated = line.rotate_around(V2::new(1.0, 0.0), Angle::quarter_rotation());
            assert!(rotated.to.dist(V2::new(1.0, 1.0)) < LENGTH_TOLERANCE);

            let bb = Line::new(V2::new(3.0, 1.0), V2::new(0.0, 2.0)).bounding_box();
            assert_eq!(bb, Some(Rect::new(V2::new(0.0, 1.0), V2::new(3.0, 2.0))));
        }

        #[test]
        fn into_path_shape_layer() {
            let lines = vec![
                Line::new(V2::new(0.0, 0.0), V2::new(1.0, 0.0)),
                Line::new(V2::new(1.0, 0.0), V2::new(1.0, 1.0)),
            ];
            let layer: Layer = lines.iter().copied().collect();
            assert_eq!(layer.len(), 2);

            let path: Path = lines[0].into();
            assert_eq!(path.len(), 2);
            assert_eq!(path.length(), 1.0);

            let segments: Vec<Line> = Path::new_from(vec![
                V2::new(0.0, 0.0),
                V2::new(1.0, 0.0),
                V2::new(1.0, 1.0),
            ])
            .segments()
            .collect();
            assert_eq!(segments, lines);
            let _ = SampleSettings::default();
        }
    }
}
