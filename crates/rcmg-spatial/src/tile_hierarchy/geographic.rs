//! 以大地经纬度划分的二根四叉树。键在同一参考体和数据修订内有效。
use super::{TileHierarchy, TileNode};
use alloc::{format, string::String, vec::Vec};
use core::f64::consts::{FRAC_PI_2, PI};
use rcmg_geometry::geodesy::{GeodeticPosition, ReferenceEllipsoid};

/// 0 级两列一行。从西向东、从南向北编号。每升一级两轴各二分。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GeographicTile {
    level: u32,
    x: u32,
    y: u32,
}
impl GeographicTile {
    /// 构造稳定键，层级为 0 至 30。超出范围不会环绕。
    pub fn new(level: u32, x: u32, y: u32) -> Result<Self, String> {
        if level > 30 || x >= (2u32 << level) || y >= (1u32 << level) {
            return Err("地理瓦片级别或行列越界".into());
        }
        Ok(Self { level, x, y })
    }
    /// 在给定级别查找位置。边界归东、北侧，经线 ±π 归第零列，两极归第零列。
    pub fn locate(level: u32, longitude_rad: f64, latitude_rad: f64) -> Result<Self, String> {
        if level > 30
            || !(-PI..=PI).contains(&longitude_rad)
            || !(-FRAC_PI_2..=FRAC_PI_2).contains(&latitude_rad)
        {
            return Err("经纬度或层级无效".into());
        }
        let rows = 1u32 << level;
        // 同 bounds_rad 比较，避免经度略小于边界时加 π 的舍入把点推到相邻块。
        let axis = |v: f64, offset: u32, count: u32| {
            let mut lo = 0;
            let mut hi = count;
            while hi - lo > 1 {
                let m = (lo + hi) / 2;
                if v < edge(m, offset, rows) {
                    hi = m;
                } else {
                    lo = m;
                }
            }
            lo
        };
        let x = if longitude_rad.abs() == PI || latitude_rad.abs() == FRAC_PI_2 {
            0
        } else {
            axis(longitude_rad, 2, 2 * rows)
        };
        Self::new(level, x, axis(latitude_rad, 1, rows))
    }
    /// 返回层级、列、行。
    pub fn key(self) -> [u32; 3] {
        [self.level, self.x, self.y]
    }
    /// 返回西、南、东、北边界，单位弧度。相邻级共边由同一二进制分数生成。
    pub fn bounds_rad(self) -> [f64; 4] {
        let rows = 1u32 << self.level;
        [
            edge(self.x, 2, rows),
            edge(self.y, 1, rows),
            edge(self.x + 1, 2, rows),
            edge(self.y + 1, 1, rows),
        ]
    }

    /// 对指定子树生成替换式层次与逐节点键。调用者提供各层有效误差和全域椭球高界（m）。
    /// 首项为当前层，最多 8 层即 21845 个节点。内容标识为 level/x/y，由调用者绑定。
    pub fn hierarchy(
        self,
        body: ReferenceEllipsoid,
        heights_m: [f64; 2],
        errors_m: &[f64],
    ) -> Result<(TileHierarchy, Vec<Self>), String> {
        if errors_m.is_empty()
            || errors_m.len() > 8
            || self.level + errors_m.len() as u32 > 31
            || errors_m.iter().any(|v| !v.is_finite() || *v < 0.)
            || errors_m.windows(2).any(|w| w[1] > w[0])
            || heights_m[0] > heights_m[1]
        {
            return Err("子树层级、误差序列或高度区间无效".into());
        }
        for height_m in heights_m {
            body.to_fixed(GeodeticPosition {
                longitude_rad: 0.,
                latitude_rad: 0.,
                height_m,
            })
            .map_err(|e| format!("{e}"))?;
        }
        let n = (4usize.pow(errors_m.len() as u32) - 1) / 3;
        let mut nodes = Vec::with_capacity(n);
        let mut keys = Vec::with_capacity(n);
        self.append(body, heights_m, errors_m, &mut nodes, &mut keys)?;
        Ok((TileHierarchy::new(nodes, 0)?, keys))
    }
    fn append(
        self,
        body: ReferenceEllipsoid,
        h: [f64; 2],
        errors: &[f64],
        nodes: &mut Vec<TileNode>,
        keys: &mut Vec<Self>,
    ) -> Result<usize, String> {
        let [w, s, e, n] = self.bounds_rad();
        let [a, b] = body.axes_m();
        let mid = (h[0] + h[1]) * 0.5;
        let q = body
            .to_fixed(GeodeticPosition {
                longitude_rad: (w + e) * 0.5,
                latitude_rad: (s + n) * 0.5,
                height_m: mid,
            })
            .map_err(|e| format!("{e}"))?;
        // 经纬参数导数正交，曲率半径均不超过 a²/b。先沿中间高度曲面到点，再沿法线。
        let radius = (a * (a / b) + mid.abs()) * rcmg_scalar::Root::hypot(e - w, n - s) * 0.5
            + (h[1] - h[0]) * 0.5
            + 32. * f64::EPSILON * (a + mid.abs());
        let [level, x, y] = self.key();
        let i = nodes.len();
        keys.push(self);
        nodes.push(TileNode {
            center: [q.x, q.y, q.z],
            radius,
            geometric_error: errors[0],
            content: Some(format!("{level}/{x}/{y}")),
            children: Vec::new(),
        });
        if errors.len() > 1 {
            let mut children = Vec::with_capacity(4);
            for j in 0..4 {
                let child = Self::new(level + 1, x * 2 + j % 2, y * 2 + j / 2)?;
                children.push(child.append(body, h, &errors[1..], nodes, keys)?);
            }
            nodes[i].children = children;
        }
        Ok(i)
    }
}
fn edge(i: u32, offset: u32, rows: u32) -> f64 {
    (2. * f64::from(i) / f64::from(rows) - f64::from(offset)) * FRAC_PI_2
}
