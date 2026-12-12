//! 增量平面排列的共享端点组件回归。

use alloc::vec::Vec;

use super::{
    PlanarArrangementCache, PlanarArrangementCurve, PlanarArrangementOptions, PlanarCurveInput,
    PlanarCurveIntersection,
};

#[derive(Clone)]
struct Segment {
    start: [f32; 2],
    end: [f32; 2],
    false_hit: bool,
}

impl PlanarArrangementCurve for Segment {
    fn parameter_range(&self) -> (f32, f32) {
        (0.0, 1.0)
    }
    fn point(&self, parameter: f32) -> [f32; 2] {
        [
            self.start[0] + (self.end[0] - self.start[0]) * parameter,
            self.start[1] + (self.end[1] - self.start[1]) * parameter,
        ]
    }
    fn derivative(&self, _parameter: f32) -> [f32; 2] {
        [self.end[0] - self.start[0], self.end[1] - self.start[1]]
    }
    fn intersections(
        &self,
        _other: &Self,
        _tolerance: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError> {
        Ok(crate::planar_arrangement::query_fixture_report(
            {
                if self.false_hit {
                    vec![PlanarCurveIntersection {
                        point: [3.0e-4, 0.0],
                        first_parameter: 3.0e-4,
                        second_parameter: 0.0,
                        tangent: true,
                    }]
                } else {
                    Vec::new()
                }
            },
            self.parameter_range(),
            _other.parameter_range(),
        ))
    }
}

#[test]
fn endpoint_connected_curves_share_one_cached_component() {
    let points = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let curves = (0..4).map(|index| PlanarCurveInput {
        source_id: format!("edge_{index}"),
        curve: Segment {
            start: points[index],
            end: points[(index + 1) % points.len()],
            false_hit: false,
        },
    });

    let cache = PlanarArrangementCache::build(curves, PlanarArrangementOptions::default());

    assert_eq!(cache.component_count(), 1);
    assert_eq!(cache.arrangement().open_components, 0);
    assert_eq!(cache.arrangement().faces.len(), 1);
}

#[test]
fn cached_arrangement_rejects_provider_hits_outside_topology_tolerance() {
    let cache = PlanarArrangementCache::build(
        [
            PlanarCurveInput {
                source_id: "a".to_string(),
                curve: Segment {
                    start: [0.0, 0.0],
                    end: [1.0, 0.0],
                    false_hit: true,
                },
            },
            PlanarCurveInput {
                source_id: "b".to_string(),
                curve: Segment {
                    start: [0.0, 0.0],
                    end: [0.0, 1.0],
                    false_hit: false,
                },
            },
        ],
        PlanarArrangementOptions {
            tolerance: 1.0e-4,
            ..PlanarArrangementOptions::default()
        },
    );

    assert_eq!(cache.arrangement().half_edges.len(), 4);
}
