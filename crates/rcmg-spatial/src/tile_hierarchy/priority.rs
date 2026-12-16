//! 共享保守范围测试。默认只影响 IO 排程，显式可见切面另受近场保护。
use super::{TileNode, TileProjection, TileView};
use alloc::{collections::BinaryHeap, string::String, vec::Vec};
use core::cmp::Reverse;
use rcmg_geometry::Frustum;
use rcmg_scalar::Root;

/// 与视图一一对应的加载关注范围。视锥以相机为原点、坐标轴同世界、单位 m。
/// 内球必须完全位于不透明实体内部，球心是固连原点，未提供时不推断。
#[derive(Clone, Copy, Debug, Default)]
pub struct TileFocus {
    pub relative_frustum: Option<Frustum>,
    pub opaque_radius_m: Option<f64>,
}

/// 透视相机相对于内球的切锥，沿视点到球心方向测量轴向距离。
struct Horizon {
    axis: [f64; 3],
    sin: f64,
    cos: f64,
    tangent_m: f64,
}

pub(super) struct PreparedFocus<'a> {
    eye: [f64; 3],
    frustum: Option<&'a Frustum>,
    horizon: Option<Horizon>,
}

/// 可见性查询借用相机视锥，供有额外依赖或多球覆盖的宿主配合 select_focused 使用。
pub struct TileVisibility<'a> {
    focus: PreparedFocus<'a>,
    keep_near_m: f64,
}

impl TileVisibility<'_> {
    /// 固连世界球心与半径均为 m。不合法的范围不能证明不可见，保守保留。
    pub fn intersects(&self, center_m: [f64; 3], radius_m: f64) -> bool {
        !radius_m.is_finite()
            || radius_m < 0.
            || center_m.iter().any(|x| !x.is_finite())
            || self
                .focus
                .intersects(center_m, radius_m, Some(self.keep_near_m))
    }
}

impl TileFocus {
    /// 准备一次视锥、内球地平线和近场保护区查询。覆盖证明与多视图并集由调用方保证。
    pub fn visibility(
        &self,
        view: &TileView,
        keep_near_m: f64,
    ) -> Result<TileVisibility<'_>, String> {
        view.validate()?;
        if !keep_near_m.is_finite() || keep_near_m < 0. {
            return Err("保护距离必须为有限非负数（m）".into());
        }
        Ok(TileVisibility {
            focus: self.prepare(view)?,
            keep_near_m,
        })
    }

    pub(super) fn prepare(&self, view: &TileView) -> Result<PreparedFocus<'_>, String> {
        let eye = view.position;
        let mut focus = PreparedFocus {
            eye,
            frustum: self.relative_frustum.as_ref(),
            horizon: None,
        };
        if let Some(radius) = self.opaque_radius_m {
            if !radius.is_finite() || radius <= 0.0 {
                return Err("不透明内球半径必须为有限正数（m）".into());
            }
            let range = norm(eye);
            // 正交射线没有共同锥顶。相机位于球内、球面或数值不可用时保守保留。
            if matches!(view.projection, TileProjection::Perspective { .. })
                && range.is_finite()
                && range > radius
            {
                let sin = radius / range;
                let cos = Root::sqrt((1. - sin) * (1. + sin));
                focus.horizon = Some(Horizon {
                    axis: eye.map(|x| -x / range),
                    sin,
                    cos,
                    tangent_m: range * cos * cos,
                });
            }
        }
        Ok(focus)
    }
}

fn norm(x: [f64; 3]) -> f64 {
    Root::hypot(Root::hypot(x[0], x[1]), x[2])
}

impl PreparedFocus<'_> {
    pub(super) fn foreground(&self, node: &TileNode) -> bool {
        self.intersects(node.center, node.radius, None)
    }

    fn intersects(&self, center: [f64; 3], r: f64, keep_m: Option<f64>) -> bool {
        let v: [f64; 3] = core::array::from_fn(|i| center[i] - self.eye[i]);
        if let Some(keep) = keep_m {
            // 在昂贵的距离计算之前先筛去保护区立方体以外的球。
            let radius = (r + keep) * (1. + 16. * f64::EPSILON);
            if v.iter().all(|x| x.abs() <= radius) && norm(v) <= radius {
                return true;
            }
        }
        if let Some(frustum) = self.frustum {
            // 先用 f64 相减，再与原渲染相机的 f32 平面比较。给边界留投影舍入余量。
            let p = v.map(|x| x as f32);
            let scale = p.iter().fold(r as f32, |s, x| s.max(x.abs()));
            let padded = r as f32 + 32. * f32::EPSILON * scale.max(1.);
            if padded.is_finite()
                && !frustum.intersects_sphere(rcmg_core::XYZ::new(p[0], p[1], p[2]), padded)
            {
                return false;
            }
        }
        if let Some(h) = &self.horizon {
            let z = v[0] * h.axis[0] + v[1] * h.axis[1] + v[2] * h.axis[2];
            let radial = norm(core::array::from_fn(|i| v[i] - z * h.axis[i]));
            // 整个球都越过切点平面且完全在锥内，才能降为背景。擦边和非有限值保留。
            let margin = r + 64. * f64::EPSILON * (z.abs() + radial + h.tangent_m);
            if z - h.tangent_m > margin && z * h.sin - radial * h.cos > margin {
                return false;
            }
        }
        true
    }
}

// 堆顶始终为当前最差项。非负 f64 的位序即数值序，无穷 SSE 优先。
type Rank = (u8, bool, Reverse<u64>, usize);

#[derive(Default)]
pub(super) struct Requests(BinaryHeap<Rank>);

impl Requests {
    /// 返回是否有候选因名额不足被截掉。容量只随实际入堆数增长。
    pub(super) fn offer(
        &mut self,
        limit: usize,
        index: usize,
        depth: u8,
        foreground: bool,
        error: f64,
    ) -> bool {
        let rank = (depth, !foreground, Reverse(error.to_bits()), index);
        if self.0.len() < limit {
            self.0.push(rank);
            false
        } else {
            if let Some(mut worst) = self.0.peek_mut()
                && rank < *worst
            {
                *worst = rank;
            }
            true
        }
    }

    pub(super) fn finish(self) -> Vec<usize> {
        self.0.into_sorted_vec().into_iter().map(|r| r.3).collect()
    }
}
