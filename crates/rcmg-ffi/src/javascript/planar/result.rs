//! Owner结果到TypedArray的单次打包；输出容量先计费，getter明确复制。
use rcmg_topo::polygon::PolygonSet;
use wasm_bindgen::prelude::*;

/// 同一调用的完整正规材料域快照，不接受跨修订编辑索引。
#[wasm_bindgen]
pub struct PlanarRegionResult {
    coordinates: Vec<f64>,
    ring_ends: Vec<u32>,
    region_ends: Vec<u32>,
    edge_source_ends: Vec<u32>,
    source_edges: Vec<u32>,
    source_parameters: Vec<f64>,
    work_units: u32,
    output_bytes: u32,
    area_m2: f64,
}

#[wasm_bindgen]
impl PlanarRegionResult {
    /// 平铺XY，单位m；返回独立Float64Array副本。
    #[wasm_bindgen(getter)]
    pub fn coordinates(&self) -> Vec<f64> {
        self.coordinates.clone()
    }
    /// 每环累计顶点数；环内末点不重复首点。
    #[wasm_bindgen(getter, js_name = ringEnds)]
    pub fn ring_ends(&self) -> Vec<u32> {
        self.ring_ends.clone()
    }
    /// 每区域累计环数；每区域第一环为CCW外环，随后为CW孔。
    #[wasm_bindgen(getter, js_name = regionEnds)]
    pub fn region_ends(&self) -> Vec<u32> {
        self.region_ends.clone()
    }
    /// 每条输出有向边的累计来源记录数；边顺序与平铺顶点相同。
    #[wasm_bindgen(getter, js_name = edgeSourceEnds)]
    pub fn edge_source_ends(&self) -> Vec<u32> {
        self.edge_source_ends.clone()
    }
    /// 每来源三值`[operand0=A/1=B, contour, edge]`，均为原输入快照序号。
    #[wasm_bindgen(getter, js_name = sourceEdges)]
    pub fn source_edges(&self) -> Vec<u32> {
        self.source_edges.clone()
    }
    /// 每来源二值`[start,end]`原边参数；反向来源可递减，不静默换方向。
    #[wasm_bindgen(getter, js_name = sourceParameters)]
    pub fn source_parameters(&self) -> Vec<f64> {
        self.source_parameters.clone()
    }
    /// 原Owner累计工作项；不含FFI打包/传输/复制，不是毫秒。
    #[wasm_bindgen(getter, js_name = workUnits)]
    pub fn work_units(&self) -> u32 {
        self.work_units
    }
    /// 六个结果数组的实际字节总数；不含内核暂存和getter副本。
    #[wasm_bindgen(getter, js_name = outputBytes)]
    pub fn output_bytes(&self) -> u32 {
        self.output_bytes
    }
    /// 原Owner的离散材料面积估计m²，不是精确面积证书。
    #[wasm_bindgen(getter, js_name = estimatedAreaM2)]
    pub fn area_m2(&self) -> f64 {
        self.area_m2
    }
}

pub(in crate::javascript) fn pack(
    set: PolygonSet,
    limit: u32,
) -> Result<PlanarRegionResult, String> {
    let (mut vertices, mut rings, mut sources) = (0usize, 0usize, 0usize);
    for boundary in set.boundaries() {
        if boundary.sources.len() != boundary.polygon.vertices.len() {
            return Err("polygon: InvalidTopology source rows".into());
        }
        vertices = add(vertices, boundary.polygon.vertices.len())?;
        rings = add(rings, 1)?;
        for edge in &boundary.sources {
            sources = add(sources, edge.len())?;
        }
    }
    // 坐标16B/顶点、逐边来源结束4B/顶点、环与区域结束4B、来源(3u32+2f64)28B。
    let bytes = [
        vertices.checked_mul(20),
        rings.checked_mul(4),
        set.regions.len().checked_mul(4),
        sources.checked_mul(28),
    ]
    .into_iter()
    .try_fold(0usize, |n, value| {
        add(n, value.ok_or("budget: output size overflow")?)
    })?;
    if bytes > limit as usize {
        return Err("budget: output arrays exceeded".into());
    }
    let mut result = PlanarRegionResult {
        coordinates: Vec::with_capacity(2 * vertices),
        ring_ends: Vec::with_capacity(rings),
        region_ends: Vec::with_capacity(set.regions.len()),
        edge_source_ends: Vec::with_capacity(vertices),
        source_edges: Vec::with_capacity(3 * sources),
        source_parameters: Vec::with_capacity(2 * sources),
        work_units: index(set.work_units)?,
        output_bytes: index(bytes)?,
        area_m2: set.area_m2().map_err(|e| format!("polygon: {e:?}"))?,
    };
    for region in &set.regions {
        for boundary in core::iter::once(&region.outer).chain(&region.holes) {
            for (p, edge_sources) in boundary.polygon.vertices.iter().zip(&boundary.sources) {
                result.coordinates.extend([p.x, p.y]);
                for source in edge_sources {
                    result.source_edges.extend([
                        source.operand as u32,
                        index(source.contour)?,
                        index(source.edge)?,
                    ]);
                    result.source_parameters.extend(source.parameters);
                }
                result
                    .edge_source_ends
                    .push(index(result.source_parameters.len() / 2)?);
            }
            result.ring_ends.push(index(result.coordinates.len() / 2)?);
        }
        result.region_ends.push(index(result.ring_ends.len())?);
    }
    Ok(result)
}
fn add(a: usize, b: usize) -> Result<usize, String> {
    a.checked_add(b)
        .ok_or_else(|| "budget: output size overflow".into())
}
fn index(n: usize) -> Result<u32, String> {
    u32::try_from(n).map_err(|_| "budget: output index overflow".into())
}
