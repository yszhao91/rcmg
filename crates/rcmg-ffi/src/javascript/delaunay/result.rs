//! 输出所有权与字节计费；原来源64位身份绝不转f64。
use super::super::limits::count;
use rcmg_algo::delaunay2::{
    Delaunay2, DelaunayDimension, DelaunayEditMode, DelaunayEditReport, DelaunaySnapshot,
};
use std::{format, string::String, vec::Vec};
use wasm_bindgen::prelude::*;

/// 快照副本。所有数组getter均复制，free本对象或编辑图不影响既有TypedArray。
#[wasm_bindgen]
pub struct DelaunayResult {
    inner: DelaunaySnapshot,
    bytes: u32,
}
#[wasm_bindgen]
impl DelaunayResult {
    /// 当前图内修订BigInt，不构成跨图身份。
    #[wasm_bindgen(getter)]
    pub fn revision(&self) -> u64 {
        self.inner.revision.raw()
    }
    /// 几何维数：0空、1单点、2共线、3平面三角网。
    #[wasm_bindgen(getter)]
    pub fn dimension(&self) -> u32 {
        match self.inner.dimension {
            DelaunayDimension::Empty => 0,
            DelaunayDimension::Point => 1,
            DelaunayDimension::Line => 2,
            DelaunayDimension::Plane => 3,
        }
    }
    /// XY平铺（m），点号只属于本快照。
    #[wasm_bindgen(getter)]
    pub fn coordinates(&self) -> Vec<f64> {
        self.inner
            .points_m
            .iter()
            .flat_map(|p| [p.x, p.y])
            .collect()
    }
    /// 每站点累计来源数。
    #[wasm_bindgen(getter,js_name=sourceEnds)]
    pub fn source_ends(&self) -> Vec<u32> {
        self.inner.source_ends.clone()
    }
    /// 全部原身份BigUint64Array，组内递增。
    #[wasm_bindgen(getter,js_name=sourceIds)]
    pub fn source_ids(&self) -> Vec<u64> {
        self.inner.source_ids.clone()
    }
    /// 无向边平铺，每边两个点号。
    #[wasm_bindgen(getter)]
    pub fn edges(&self) -> Vec<u32> {
        self.inner.edges.iter().flatten().copied().collect()
    }
    /// CCW三角平铺，每三值一三角。
    #[wasm_bindgen(getter)]
    pub fn triangles(&self) -> Vec<u32> {
        self.inner.triangles.iter().flatten().copied().collect()
    }
    /// 三角侧对边侧号；边界为u32::MAX，非顶点索引。
    #[wasm_bindgen(getter,js_name=oppositeHalfedges)]
    pub fn opposite_halfedges(&self) -> Vec<u32> {
        self.inner
            .opposite_halfedges
            .iter()
            .map(|v| v.unwrap_or(u32::MAX))
            .collect()
    }
    /// 平面CCW凸包；共线仅两端点，单点仅一点。
    #[wasm_bindgen(getter)]
    pub fn hull(&self) -> Vec<u32> {
        self.inner.hull.clone()
    }
    /// 一份完整返回数组的字节数，不含重复getter、Owner/临时内存。
    #[wasm_bindgen(getter,js_name=outputBytes)]
    pub fn output_bytes(&self) -> u32 {
        self.bytes
    }
}
pub(super) fn snapshot(owner: &Delaunay2, limit: f64) -> Result<DelaunayResult, String> {
    let limit = count(limit)?;
    // 每条公开记录至少4字节；先以此限制Owner导出中间数组的最大记录数。
    let inner = owner
        .snapshot(limit as usize / 4)
        .map_err(|e| format!("{e}"))?;
    from_snapshot(inner, limit)
}
pub(super) fn from_snapshot(inner: DelaunaySnapshot, limit: u32) -> Result<DelaunayResult, String> {
    let sizes = [
        (inner.points_m.len(), 20usize),
        (inner.source_ids.len(), 8),
        (inner.edges.len(), 8),
        (inner.triangles.len(), 12),
        (inner.opposite_halfedges.len(), 4),
        (inner.hull.len(), 4),
    ];
    let bytes = sizes
        .into_iter()
        .try_fold(0usize, |sum, (n, size)| {
            sum.checked_add(n.checked_mul(size)?)
        })
        .ok_or("Delaunay output: size overflow")?;
    if bytes > limit as usize {
        return Err("Delaunay output: Capacity".into());
    }
    Ok(DelaunayResult {
        inner,
        bytes: bytes as u32,
    })
}
/// 一次实际提交回执，修订和ID均不以浮点传输。
#[wasm_bindgen]
pub struct DelaunayUpdate {
    /// 0无变化、1来源修改、2局部、3完整重建。
    pub mode: u32,
    /// 提交前图内修订BigInt。
    pub before: u64,
    /// 提交后图内修订BigInt。
    pub after: u64,
    /// 本次公开工作项。
    pub work_units: usize,
    /// 删除的旧站点连接度；未删除站点时0。
    pub old_degree: usize,
}
impl From<DelaunayEditReport> for DelaunayUpdate {
    fn from(r: DelaunayEditReport) -> Self {
        Self {
            mode: match r.mode {
                DelaunayEditMode::Unchanged => 0,
                DelaunayEditMode::SourcesOnly => 1,
                DelaunayEditMode::Local => 2,
                DelaunayEditMode::Rebuilt => 3,
            },
            before: r.before.raw(),
            after: r.after.raw(),
            work_units: r.work_units,
            old_degree: r.old_degree,
        }
    }
}
