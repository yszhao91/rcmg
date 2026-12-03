//! 唯一weld正文的静态key/accept；不改写原mesh坐标或源triangle身份。
use super::super::quadric::{Point, distance2};
mod sealed {
    pub trait Sealed {}
}

pub(crate) trait WeldPolicy: sealed::Sealed {
    type Key: Ord + Copy;
    fn key(point: Point, tolerance: f64) -> Self::Key;
    fn candidate_keys(key: Self::Key) -> impl Iterator<Item = Self::Key>;
    fn accepts(first: Point, second: Point, tolerance: f64) -> bool;
}
pub(crate) struct MetricWeld;
impl sealed::Sealed for MetricWeld {}
impl WeldPolicy for MetricWeld {
    type Key = [i64; 3];
    fn key(point: Point, tolerance: f64) -> Self::Key {
        // floor 单元宽为 tolerance；闭距离球只可能落在本桶及相邻桶。
        // round 在 -0.5/+0.5 的闭边界会隔两桶，不能沿用。
        point.map(|item| (item / tolerance).floor() as i64)
    }
    fn candidate_keys(key: Self::Key) -> impl Iterator<Item = Self::Key> {
        (-1_i64..=1).flat_map(move |x| {
            (-1_i64..=1).flat_map(move |y| {
                (-1_i64..=1).filter_map(move |z| {
                    Some([
                        key[0].checked_add(x)?,
                        key[1].checked_add(y)?,
                        key[2].checked_add(z)?,
                    ])
                })
            })
        })
    }
    fn accepts(first: Point, second: Point, tolerance: f64) -> bool {
        distance2(first, second) <= tolerance * tolerance
    }
}
pub(crate) struct ExactCoordinateWeld;
impl sealed::Sealed for ExactCoordinateWeld {}
impl WeldPolicy for ExactCoordinateWeld {
    type Key = [u32; 3];
    fn key(point: Point, _: f64) -> Self::Key {
        // points原本逐点从mesh的有限f32精确扩宽；只在key把±0视为同一几何坐标。
        point.map(|item| {
            if item == 0. {
                0
            } else {
                (item as f32).to_bits()
            }
        })
    }
    fn accepts(first: Point, second: Point, _: f64) -> bool {
        first == second
    }
    fn candidate_keys(key: Self::Key) -> impl Iterator<Item = Self::Key> {
        core::iter::once(key)
    }
}
