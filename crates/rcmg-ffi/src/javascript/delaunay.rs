//! 正式JS对象持有同一Algo Owner；无另一套点集、邻接或修改内核。
mod options;
mod result;
mod voronoi;
mod voronoi_clip;
pub use options::{DelaunayOptions, DelaunayStrategy};
use rcmg_algo::delaunay2::Delaunay2;
use rcmg_core::XY;
pub use result::{DelaunayResult, DelaunayUpdate};
use std::{format, string::String, vec::Vec};
pub use voronoi::VoronoiResult;
pub use voronoi_clip::{VoronoiCellResult, VoronoiClipOptions};
use wasm_bindgen::prelude::*;

/// 当前WASM实例拥有的图。source IDs使用BigUint64Array/BigInt，不经JS Number。
/// free后对象失效；快照getter返回独立TypedArray，后续编辑/free不改写这些副本。
/// 快照索引只对快照有效；修改只接受原作者ID，不接收旧关系句柄。
#[wasm_bindgen(js_name = DelaunayGraph)]
pub struct DelaunayGraph {
    owner: Delaunay2,
}
#[wasm_bindgen]
impl DelaunayGraph {
    /// 成对XY（m），每点一个原u64身份；重复位置保全部来源，重复ID拒绝。
    /// 同步构建/查询。大任务在Worker执行；后端单次调用不是可抢占操作。
    #[wasm_bindgen(constructor)]
    pub fn new(
        coordinates: &[f64],
        source_ids: &[u64],
        options: &DelaunayOptions,
    ) -> Result<DelaunayGraph, JsValue> {
        build(coordinates, source_ids, options)
            .map(|owner| Self { owner })
            .map_err(js_error)
    }
    /// 当前不同位置数量。
    #[wasm_bindgen(getter,js_name=siteCount)]
    pub fn site_count(&self) -> usize {
        self.owner.site_count()
    }
    /// 当前全部原身份数量。
    #[wasm_bindgen(getter,js_name=sourceCount)]
    pub fn source_count(&self) -> usize {
        self.owner.source_count()
    }
    /// 当前修订BigInt，只在所属图内有意义。
    #[wasm_bindgen(getter)]
    pub fn revision(&self) -> u64 {
        self.owner.revision().raw()
    }
    /// 导出完整快照；max_output_bytes只计返回数组，不含Owner/中间副本/getter副本。
    pub fn snapshot(&self, max_output_bytes: f64) -> Result<DelaunayResult, JsValue> {
        result::snapshot(&self.owner, max_output_bytes).map_err(js_error)
    }
    /// 同一修订的DT+Voronoi。无界线/射线与共圆零长边显式保留；数组getter复制。
    /// 返回预算含primal与dual；takePrimal只转移一次，不重复复制原图。
    pub fn voronoi(&self, max_output_bytes: f64) -> Result<VoronoiResult, JsValue> {
        voronoi::snapshot(&self.owner, max_output_bytes).map_err(js_error)
    }
    /// 插入原ID（BigInt）和米制点；返回实际Local/SourcesOnly/重建等路径。
    pub fn insert(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "bigint")] id: JsValue,
        x_m: f64,
        y_m: f64,
    ) -> Result<DelaunayUpdate, JsValue> {
        self.owner
            .insert(source_id(id)?, XY::new(x_m, y_m))
            .map(Into::into)
            .map_err(|e| js_error(format!("{e}")))
    }
    /// 移动原身份；容量/数值/预算拒绝保持原图及修订。
    #[wasm_bindgen(js_name=movePoint)]
    pub fn move_point(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "bigint")] id: JsValue,
        x_m: f64,
        y_m: f64,
    ) -> Result<DelaunayUpdate, JsValue> {
        self.owner
            .move_point(source_id(id)?, XY::new(x_m, y_m))
            .map(Into::into)
            .map_err(|e| js_error(format!("{e}")))
    }
    /// 删除原身份；同位置还有来源时只改来源。
    pub fn remove(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "bigint")] id: JsValue,
    ) -> Result<DelaunayUpdate, JsValue> {
        self.owner
            .remove(source_id(id)?)
            .map(Into::into)
            .map_err(|e| js_error(format!("{e}")))
    }
    /// 最近站点的全部来源；空图为空数组。max_source_ids为返回身份数量上限。
    /// 在复制cohort之前检查数量；数值错误或输出超限均不当作未命中。
    #[wasm_bindgen(js_name=nearestSources)]
    pub fn nearest_sources(
        &self,
        x_m: f64,
        y_m: f64,
        max_source_ids: f64,
    ) -> Result<Vec<u64>, JsValue> {
        let limit = super::limits::count(max_source_ids).map_err(js_error)? as usize;
        let site = self
            .owner
            .nearest(XY::new(x_m, y_m))
            .map_err(|e| js_error(format!("{e}")))?;
        match site {
            None => Ok(Vec::new()),
            Some(s) if s.source_count() <= limit => Ok(s.source_ids().collect()),
            Some(_) => Err(js_error("Delaunay nearest sources: Capacity".into())),
        }
    }
}
fn js_error(error: String) -> JsValue {
    JsValue::from_str(&error)
}
// JS→u64 ABI本身会取低64位；先检查原BigInt，拒绝负值/溢出及Number。
fn source_id(value: JsValue) -> Result<u64, JsValue> {
    u64::try_from(value)
        .map_err(|_| JsValue::from_str("Delaunay source ID: expected bigint in 0..=2^64-1"))
}
fn build(coordinates: &[f64], ids: &[u64], options: &DelaunayOptions) -> Result<Delaunay2, String> {
    let options = options.owner_options()?;
    let (points, remainder) = coordinates.as_chunks::<2>();
    if !remainder.is_empty() || points.len() != ids.len() {
        return Err("Delaunay input: expected XY pairs and one u64 ID per point".into());
    }
    if ids.len() > options.max_sources {
        return Err("Delaunay2: Capacity".into());
    }
    let input: Vec<_> = points
        .iter()
        .zip(ids)
        .map(|(p, &id)| (id, XY::new(p[0], p[1])))
        .collect();
    Delaunay2::from_points(&input, options).map_err(|e| format!("{e}"))
}
