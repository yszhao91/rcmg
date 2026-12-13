//! 有限域裁剪只转换出站合同；规范材料仍为原PlanarRegionResult。
use super::super::{
    limits::count,
    planar::{PlanarFillRule, PlanarRegionResult, contours, result::pack},
};
use super::{DelaunayGraph, source_id};
use rcmg_topo::polygon::{ClipConstraint, PolygonOptions};
use wasm_bindgen::prelude::*;

/// 有限域裁剪选项；所有JS数量在原Number校验后转换，不回绕。
#[wasm_bindgen(js_name = VoronoiClipOptions)]
pub struct VoronoiClipOptions {
    /// 输入域填充规则；内部凸环规则由Owner明确固定。
    pub fill_rule: PlanarFillRule,
    /// 材料绝对容差，m；构造包围超过此值拒绝。
    pub tolerance_m: f64,
    /// 原domain输入顶点上限。
    pub max_input_vertices: f64,
    /// 邻域及中间表记录上限。
    pub max_intermediate_records: f64,
    /// 各阶段累计高层工作预算，非指令/毫秒。
    pub max_work: f64,
    /// 返回材料和全部来源/包围数组各一次的总字节数，不含临时内存。
    pub max_output_bytes: f64,
}
#[wasm_bindgen]
impl VoronoiClipOptions {
    /// 与原Topo默认预算一致，默认输出1MiB。
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let o = PolygonOptions::default();
        Self {
            fill_rule: PlanarFillRule::EvenOdd,
            tolerance_m: o.tolerance_m,
            max_input_vertices: o.max_input_vertices as f64,
            max_intermediate_records: o.max_intermediate_records as f64,
            max_work: o.max_work as f64,
            max_output_bytes: 1048576.,
        }
    }
}
impl Default for VoronoiClipOptions {
    fn default() -> Self {
        Self::new()
    }
}
/// 同一修订有限材料快照，所有getter复制；free不使已复制数组失效。
#[wasm_bindgen]
pub struct VoronoiCellResult {
    material: Option<PlanarRegionResult>,
    revision: u64,
    source: u64,
    work: u32,
    error: f64,
    bytes: u32,
    neighbors: Vec<u64>,
    enclosure: Vec<f64>,
    bounds: Vec<f64>,
    constraints: Vec<u32>,
}
#[wasm_bindgen]
impl VoronoiCellResult {
    /// 原材料所有权只转移一次，其边来源operand0为domain、operand1为enclosure。
    #[wasm_bindgen(js_name=takeMaterial)]
    pub fn take_material(&mut self) -> Result<PlanarRegionResult, JsValue> {
        self.material
            .take()
            .ok_or_else(|| JsValue::from_str("Voronoi material already taken"))
    }
    /// 原图内修订BigInt。
    #[wasm_bindgen(getter)]
    pub fn revision(&self) -> u64 {
        self.revision
    }
    /// 当前cohort代表原身份BigInt。
    #[wasm_bindgen(getter,js_name=sourceId)]
    pub fn source_id(&self) -> u64 {
        self.source
    }
    /// 全阶段累计高层工作数。
    #[wasm_bindgen(getter,js_name=workUnits)]
    pub fn work_units(&self) -> u32 {
        self.work
    }
    /// 凸构造最大绝对包围半径，m，不是最终布尔精确构造证书。
    #[wasm_bindgen(getter,js_name=constructionError)]
    pub fn construction_error(&self) -> f64 {
        self.error
    }
    /// 返回材料+附加数组各一次的总字节数。
    #[wasm_bindgen(getter,js_name=outputBytes)]
    pub fn output_bytes(&self) -> u32 {
        self.bytes
    }
    /// 每半平面原邻站代表ID，BigUint64Array。
    #[wasm_bindgen(getter,js_name=neighborSources)]
    pub fn neighbor_sources(&self) -> Vec<u64> {
        self.neighbors.clone()
    }
    /// 初始框与邻域半平面交所得凸轮廓，平铺XY m。
    #[wasm_bindgen(getter,js_name=enclosureCoordinates)]
    pub fn enclosure_coordinates(&self) -> Vec<f64> {
        self.enclosure.clone()
    }
    /// 每凸顶点xmin/xmax/ymin/ymax包围，m。
    #[wasm_bindgen(getter,js_name=enclosureBounds)]
    pub fn enclosure_bounds(&self) -> Vec<f64> {
        self.bounds.clone()
    }
    /// 每凸顶点入边来源两值：kind0框边/1邻域，index为0..3或neighborSources序号。
    #[wasm_bindgen(getter,js_name=incomingConstraints)]
    pub fn incoming_constraints(&self) -> Vec<u32> {
        self.constraints.clone()
    }
}
#[wasm_bindgen]
impl DelaunayGraph {
    /// 将原ID单元裁剪到有限直边域，凹形/孔/多片沿同一Topo核处理。
    /// XY m平铺，每环累计顶点数；大任务放Worker。数量/错误不假作空结果。
    #[wasm_bindgen(js_name=clipVoronoiCell)]
    pub fn clip_voronoi_cell(
        &self,
        #[wasm_bindgen(unchecked_param_type = "bigint")] id: JsValue,
        xy: &[f64],
        ring_ends: &[u32],
        options: &VoronoiClipOptions,
    ) -> Result<VoronoiCellResult, JsValue> {
        let id = source_id(id)?;
        run(self, id, xy, ring_ends, options).map_err(|e| JsValue::from_str(&e))
    }
}
fn run(
    graph: &DelaunayGraph,
    id: u64,
    xy: &[f64],
    ends: &[u32],
    o: &VoronoiClipOptions,
) -> Result<VoronoiCellResult, String> {
    let limits = PolygonOptions {
        tolerance_m: o.tolerance_m,
        subject_fill: o.fill_rule.into(),
        max_input_vertices: count(o.max_input_vertices)? as usize,
        max_intermediate_records: count(o.max_intermediate_records)? as usize,
        max_work: count(o.max_work)? as usize,
        ..Default::default()
    };
    let output = count(o.max_output_bytes)?;
    if !xy.len().is_multiple_of(2) || xy.len() / 2 > limits.max_input_vertices {
        return Err("Voronoi domain input: layout/Capacity".into());
    }
    let domain = contours(xy, ends)?;
    let owner = graph.owner.voronoi();
    let cell = owner
        .cell(id)
        .map_err(|e| format!("{e}"))?
        .clip_to_domain(&domain, limits, |_| true)
        .map_err(|e| format!("{e}"))?;
    let extra = cell
        .enclosure
        .polygon
        .vertices
        .len()
        .checked_mul(56)
        .and_then(|n| {
            cell.neighbor_sources
                .len()
                .checked_mul(8)
                .and_then(|a| n.checked_add(a))
        })
        .ok_or("Voronoi clip output: size overflow")?;
    if extra > output as usize {
        return Err("Voronoi clip output: Capacity".into());
    }
    let material = pack(cell.material, output - extra as u32)?;
    let bytes = (extra as u32)
        .checked_add(material.output_bytes())
        .ok_or("Voronoi clip output: size overflow")?;
    let work = u32::try_from(cell.work_units).map_err(|_| "Voronoi clip work overflow")?;
    Ok(VoronoiCellResult {
        material: Some(material),
        revision: cell.revision.raw(),
        source: cell.source_id,
        work,
        error: cell.construction_error_m,
        bytes,
        neighbors: cell.neighbor_sources,
        enclosure: cell
            .enclosure
            .polygon
            .vertices
            .into_iter()
            .flat_map(|p| [p.x, p.y])
            .collect(),
        bounds: cell
            .enclosure
            .vertex_bounds_m
            .into_iter()
            .flatten()
            .flat_map(|b| [b.lower(), b.upper()])
            .collect(),
        constraints: cell
            .enclosure
            .incoming_constraints
            .into_iter()
            .flat_map(|c| match c {
                ClipConstraint::BoxEdge(i) => [0, i as u32],
                ClipConstraint::HalfPlane(i) => [1, i as u32],
            })
            .collect(),
    })
}
