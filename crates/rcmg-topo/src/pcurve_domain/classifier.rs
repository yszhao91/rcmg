//! 基于统一空间索引的离散参数环查询。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_spatial::{AABB, PackedRTree, PackedRTreeOptions};

use super::{ParameterFaceLocation, classify_loop, point_segment_distance_squared};

const MIN_INDEXED_SEGMENTS: usize = 32;

/// 静态参数边界使用 Packed R-Tree；动态草图索引不应混入该不可变面域对象。
#[derive(Debug, Clone)]
pub(super) struct ParameterLoopClassifier {
    minimum_y: f32,
    maximum_y: f32,
    maximum_x: f32,
    index: Option<PackedRTree<usize>>,
}

impl ParameterLoopClassifier {
    pub(super) fn build(points: &[[f32; 2]], tolerance: f32) -> Self {
        let minimum_y = points
            .iter()
            .map(|point| point[1])
            .fold(f32::INFINITY, f32::min);
        let maximum_y = points
            .iter()
            .map(|point| point[1])
            .fold(f32::NEG_INFINITY, f32::max);
        let maximum_x = points
            .iter()
            .map(|point| point[0])
            .fold(f32::NEG_INFINITY, f32::max);
        let index = (points.len() >= MIN_INDEXED_SEGMENTS)
            .then(|| {
                PackedRTree::build(
                    (0..points.len()).map(|edge| {
                        let start = points[edge];
                        let end = points[(edge + 1) % points.len()];
                        (
                            edge,
                            AABB::from_min_max(
                                XYZ::new(
                                    start[0].min(end[0]) - tolerance,
                                    start[1].min(end[1]) - tolerance,
                                    -tolerance,
                                ),
                                XYZ::new(
                                    start[0].max(end[0]) + tolerance,
                                    start[1].max(end[1]) + tolerance,
                                    tolerance,
                                ),
                            ),
                        )
                    }),
                    PackedRTreeOptions::default(),
                )
                .ok()
            })
            .flatten();
        Self {
            minimum_y,
            maximum_y,
            maximum_x,
            index,
        }
    }

    pub(super) fn classify(
        &self,
        point: [f32; 2],
        boundary: &[[f32; 2]],
        tolerance: f32,
    ) -> ParameterFaceLocation {
        let Some(index) = self.index.as_ref() else {
            return classify_loop(point, boundary, tolerance);
        };
        if point[1] < self.minimum_y - tolerance || point[1] > self.maximum_y + tolerance {
            return ParameterFaceLocation::Outside;
        }

        let point3 = XYZ::new(point[0], point[1], 0.0);
        for edge in index.query_sphere(point3, tolerance) {
            let start = boundary[*edge];
            let end = boundary[(*edge + 1) % boundary.len()];
            if point_segment_distance_squared(point, start, end) <= tolerance * tolerance {
                return ParameterFaceLocation::Boundary;
            }
        }

        let maximum_distance = self.maximum_x - point[0] + tolerance;
        if maximum_distance <= 0.0 {
            return ParameterFaceLocation::Outside;
        }
        let mut inside = false;
        for edge in index.query_ray(point3, XYZ::new(1.0, 0.0, 0.0), maximum_distance) {
            let start = boundary[*edge];
            let end = boundary[(*edge + 1) % boundary.len()];
            if (start[1] > point[1]) != (end[1] > point[1]) {
                let crossing =
                    start[0] + (point[1] - start[1]) * (end[0] - start[0]) / (end[1] - start[1]);
                if crossing > point[0] {
                    inside = !inside;
                }
            }
        }
        if inside {
            ParameterFaceLocation::Inside
        } else {
            ParameterFaceLocation::Outside
        }
    }

    pub(super) fn segment_candidates(&self, start: [f32; 2], end: [f32; 2]) -> Vec<usize> {
        let Some(index) = self.index.as_ref() else {
            return Vec::new();
        };
        let delta = [end[0] - start[0], end[1] - start[1]];
        let length = delta[0].hypot(delta[1]);
        if length <= f32::MIN_POSITIVE {
            return Vec::new();
        }
        index
            .query_ray(
                XYZ::new(start[0], start[1], 0.0),
                XYZ::new(delta[0] / length, delta[1] / length, 0.0),
                length,
            )
            .into_iter()
            .copied()
            .collect()
    }

    pub(super) const fn is_indexed(&self) -> bool {
        self.index.is_some()
    }
}
