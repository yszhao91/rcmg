//! 标准渐开线直齿轮的完整闭合外轮廓。

use alloc::vec::Vec;
use rcmg_core::FloatScalar;

use super::{SpurGearDimensions, SpurGearError, SpurGearSpecification};

/// 完整齿轮外轮廓中的一条有向曲线段。
#[derive(Debug, Clone, PartialEq)]
pub enum SpurGearOutlineSegment<T: FloatScalar> {
    /// 齿根圆到渐开线起点的径向过渡。
    Line {
        /// 有向线段起点。
        start: [T; 2],
        /// 有向线段终点。
        end: [T; 2],
    },
    /// 保留端点和端点切向的渐开线近似段。
    CubicBezier {
        /// 三次 Bézier 的四个控制点。
        control_points: [[T; 2]; 4],
    },
    /// 齿顶或齿根圆弧。
    CircularArc {
        /// 圆弧圆心。
        center: [T; 2],
        /// 有向圆弧起点。
        start: [T; 2],
        /// 有向圆弧终点。
        end: [T; 2],
        /// 是否按顺时针方向从起点走向终点。
        clockwise: bool,
    },
}

/// 参数派生尺寸和严格首尾连续的完整齿轮外轮廓。
#[derive(Debug, Clone, PartialEq)]
pub struct SpurGearOutline<T: FloatScalar> {
    /// 由输入参数计算得到的标准齿轮尺寸。
    pub dimensions: SpurGearDimensions<T>,
    /// 按轮廓方向排列且严格闭合的曲线段。
    pub segments: Vec<SpurGearOutlineSegment<T>>,
}

impl<T: FloatScalar> SpurGearSpecification<T> {
    /// 生成包含全部齿的闭合外轮廓，不包含孔、轮毂或三维特征语义。
    pub fn outline(&self, segments_per_flank: usize) -> Result<SpurGearOutline<T>, SpurGearError> {
        let dimensions = self.dimensions()?;
        let flanks = self.tooth_flanks(segments_per_flank)?;
        let clockwise_start = flanks.clockwise[0].control_points[0];
        let clockwise_tip = flanks.clockwise.last().unwrap().control_points[3];
        let counter_start = flanks.counter_clockwise[0].control_points[0];
        let counter_tip = flanks.counter_clockwise.last().unwrap().control_points[3];
        let root_clockwise = radial(clockwise_start, dimensions.root_radius);
        let root_counter = radial(counter_start, dimensions.root_radius);
        let per_tooth = segments_per_flank * 2 + 4;
        let mut segments = Vec::with_capacity(self.tooth_count as usize * per_tooth);

        for tooth in 0..self.tooth_count {
            let angle = dimensions.angular_pitch * T::from_f32(tooth as f32);
            let next_angle = dimensions.angular_pitch * T::from_f32((tooth + 1) as f32);
            segments.push(SpurGearOutlineSegment::Line {
                start: rotate(root_clockwise, angle),
                end: rotate(clockwise_start, angle),
            });
            for segment in &flanks.clockwise {
                segments.push(SpurGearOutlineSegment::CubicBezier {
                    control_points: segment.control_points.map(|point| rotate(point, angle)),
                });
            }
            segments.push(SpurGearOutlineSegment::CircularArc {
                center: [T::ZERO, T::ZERO],
                start: rotate(clockwise_tip, angle),
                end: rotate(counter_tip, angle),
                clockwise: false,
            });
            for segment in flanks.counter_clockwise.iter().rev() {
                let mut points = segment.control_points;
                points.reverse();
                segments.push(SpurGearOutlineSegment::CubicBezier {
                    control_points: points.map(|point| rotate(point, angle)),
                });
            }
            segments.push(SpurGearOutlineSegment::Line {
                start: rotate(counter_start, angle),
                end: rotate(root_counter, angle),
            });
            segments.push(SpurGearOutlineSegment::CircularArc {
                center: [T::ZERO, T::ZERO],
                start: rotate(root_counter, angle),
                end: if tooth + 1 == self.tooth_count {
                    root_clockwise
                } else {
                    rotate(root_clockwise, next_angle)
                },
                clockwise: false,
            });
        }
        Ok(SpurGearOutline {
            dimensions,
            segments,
        })
    }
}

fn radial<T: FloatScalar>(point: [T; 2], radius: T) -> [T; 2] {
    let length = (point[0] * point[0] + point[1] * point[1]).sqrt();
    [point[0] * radius / length, point[1] * radius / length]
}

fn rotate<T: FloatScalar>(point: [T; 2], angle: T) -> [T; 2] {
    let (sine, cosine) = angle.sin_cos();
    [
        point[0] * cosine - point[1] * sine,
        point[0] * sine + point[1] * cosine,
    ]
}
