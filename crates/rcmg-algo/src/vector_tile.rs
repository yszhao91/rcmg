//! 有孔平面替换域的矢量瓦片。格数仅影响候选边数量，不控制轮廓分辨率。
//! 使用局部 XZ 平面，坐标单位 m，瓦片左下闭、右上开。GPU 派生数据仅供显示。
use alloc::{vec, vec::Vec};
use rcmg_core::XY;
use rcmg_geometry::Polygon2;
use rcmg_topo::{
    BooleanOp,
    polygon::{PolygonError, PolygonFillRule, PolygonOptions, polygon_boolean},
};

/// 经过校验的单页。不可变，宿主按原始数据、瓦片、修订和精度标识管理驻留。
#[derive(Debug)]
pub struct VectorClipTile {
    words: Vec<u32>,
    area: f64,
    size: [f64; 2],
    min: [f64; 2],
}
impl VectorClipTile {
    /// 参数依次为同一局部平面上的有向环（外逆时针、孔顺时针）、最小 XZ、
    /// 最大 XZ、每轴 1 到 64 个二次幂格、输出容量（u32 字数，最多 4194304）。
    /// 合法有向材料面取并。每次至多 100000 个输入顶点，拓扑预算沿用 Topo 默认值。
    pub fn build(
        rings: &[Polygon2<f64>],
        min_m: [f64; 2],
        max_m: [f64; 2],
        side: u32,
        max_words: usize,
    ) -> Result<Self, PolygonError> {
        let [x, z] = min_m;
        let [x1, z1] = max_m;
        let size = [x1 - x, z1 - z];
        if !side.is_power_of_two() || side > 64 || size.iter().any(|v| !v.is_finite() || *v <= 0.) {
            return Err(PolygonError::InvalidInput);
        }
        let n = side as usize;
        let cap = max_words.min(4_194_304);
        if cap < 4 + 3 * n * n {
            return Err(PolygonError::BudgetExceeded);
        }
        let rect = Polygon2::new(vec![
            XY::new(x, z),
            XY::new(x1, z),
            XY::new(x1, z1),
            XY::new(x, z1),
        ]);
        let opts = PolygonOptions {
            subject_fill: PolygonFillRule::Positive,
            ..Default::default()
        };
        let clipped = polygon_boolean(rings, &[rect], BooleanOp::Intersection, opts)?;
        let area = clipped.area_m2()?;
        let mut words = vec![0; 4 + 3 * n * n];
        words[0] = side;
        let mut rows = vec![Vec::new(); n];
        let mut work = 0;
        for ring in clipped.boundaries() {
            let pts = &ring.polygon.vertices;
            for i in 0..pts.len() {
                let a = pts[i];
                let b = pts[(i + 1) % pts.len()];
                let [ax, ay] = uv(a, min_m, size)?;
                let [bx, by] = uv(b, min_m, size)?;
                if ax == bx && ay == by && a != b {
                    return Err(PolygonError::NumericResolution);
                }
                if ay == by {
                    continue;
                }
                let edge = if ay < by {
                    [ax, ay, bx, by]
                } else {
                    [bx, by, ax, ay]
                };
                let lo = (edge[1] * side as f32) as usize;
                let hi = ((edge[3] * side as f32) as usize).min(n - 1);
                work += (hi + 1 - lo) * n;
                if work > 16_777_216 {
                    return Err(PolygonError::BudgetExceeded);
                }
                for row in &mut rows[lo..=hi] {
                    row.push(edge);
                }
            }
        }
        // 右侧且跨满行的边对整个格恒定。其它候选保留原端点，避免再裁剪产生格缝。
        let step = 1. / side as f32;
        for (j, row) in rows.iter().enumerate() {
            for i in 0..n {
                let h = 4 + 3 * (n * j + i);
                words[h] = words.len() as u32;
                for &[ax, ay, bx, by] in row {
                    if by <= j as f32 * step || ax.max(bx) <= i as f32 * step {
                        continue;
                    }
                    if ax.min(bx) >= (i + 1) as f32 * step
                        && ay <= j as f32 * step
                        && by >= (j + 1) as f32 * step
                    {
                        words[h + 2] ^= 1;
                    } else {
                        if words.len() + 4 > cap {
                            return Err(PolygonError::BudgetExceeded);
                        }
                        words.extend([ax, ay, bx, by].map(f32::to_bits));
                        words[h + 1] += 1;
                    }
                }
            }
        }
        Ok(Self {
            words,
            area,
            size,
            min: min_m,
        })
    }

    /// 净裁剪面积（m²），取自 f64 拓扑结果，不用像素数估算。
    pub fn area_m2(&self) -> f64 {
        self.area
    }
    /// WGSL 只读缓冲。头四字中首字为格数，其余保留。每格三字为偏移、边数、奇偶位。
    /// 后接局部端点的四个 f32 位模式，X 最快，序列化为小端。
    pub fn words(&self) -> &[u32] {
        &self.words
    }
    /// 最大单格边循环次数。
    pub fn max_edges_per_cell(&self) -> u32 {
        let n = self.words[0] as usize;
        self.words[4..4 + 3 * n * n]
            .as_chunks::<3>()
            .0
            .iter()
            .map(|c| c[1])
            .max()
            .unwrap_or(0)
    }
    /// 以同一显示精度查询页内米制点，右上边界及页外返回 None。
    pub fn covers(&self, point_m: [f64; 2]) -> Option<bool> {
        let [x, y] = core::array::from_fn(|i| (point_m[i] - self.min[i]) / self.size[i]);
        if !(0.0..1.).contains(&x) || !(0.0..1.).contains(&y) {
            return None;
        }
        let x = (x as f32).min(1f32.next_down());
        let y = (y as f32).min(1f32.next_down());
        let n = self.words[0];
        let h = 4 + 3 * ((y * n as f32) as u32 * n + (x * n as f32) as u32) as usize;
        let start = self.words[h] as usize;
        let mut inside = self.words[h + 2] != 0;
        for edge in self.words[start..start + 4 * self.words[h + 1] as usize]
            .as_chunks::<4>()
            .0
        {
            let [ax, ay, bx, by] = edge.map(f32::from_bits);
            if ay <= y && y < by && (x - ax) * (by - ay) < (bx - ax) * (y - ay) {
                inside = !inside;
            }
        }
        Some(inside)
    }
}
fn uv(p: XY<f64>, min: [f64; 2], size: [f64; 2]) -> Result<[f32; 2], PolygonError> {
    let v = [
        ((p.x - min[0]) / size[0]) as f32,
        ((p.y - min[1]) / size[1]) as f32,
    ];
    if v.iter().any(|q| !(-1e-6..=1.000001).contains(q)) {
        return Err(PolygonError::NumericResolution);
    }
    Ok(v.map(|q| q.clamp(0., 1.)))
}
