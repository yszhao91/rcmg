//! 对偶出站只打包/计费，原几何与判号唯一来自Algo/Geometry。
use super::super::limits::count;
use super::{DelaunayResult, result};
use rcmg_algo::delaunay2::{
    Delaunay2,
    voronoi::{VoronoiCellKind, VoronoiEdgeGeometry as G},
};
use wasm_bindgen::prelude::*;

/// 独立快照；全部getter返回副本。无界几何不以任意远点代替。
#[wasm_bindgen]
pub struct VoronoiResult {
    primal: Option<DelaunayResult>,
    vertices: Vec<f64>,
    bounds: Vec<f64>,
    exact: Vec<u8>,
    kinds: Vec<u8>,
    edge_vertices: Vec<u32>,
    directions: Vec<f64>,
    origins: Vec<f64>,
    zero: Vec<u8>,
    cell_ends: Vec<u32>,
    cell_kinds: Vec<u8>,
    incidences: Vec<u32>,
    revision: u64,
    bytes: u32,
}
#[wasm_bindgen]
impl VoronoiResult {
    /// 原图所有权只转移一次；后续调用明确拒绝，其余对偶getter仍可用。
    #[wasm_bindgen(js_name=takePrimal)]
    pub fn take_primal(&mut self) -> Result<DelaunayResult, JsValue> {
        self.primal
            .take()
            .ok_or_else(|| JsValue::from_str("Voronoi primal already taken"))
    }
    /// 同一源图修订BigInt。
    #[wasm_bindgen(getter)]
    pub fn revision(&self) -> u64 {
        self.revision
    }
    /// 三角外心XY，m；序号对应primal三角，不是作者ID。
    #[wasm_bindgen(getter)]
    pub fn vertices(&self) -> Vec<f64> {
        self.vertices.clone()
    }
    /// 每外心xmin/xmax/ymin/ymax真实坐标包围，m。
    #[wasm_bindgen(getter,js_name=vertexBounds)]
    pub fn vertex_bounds(&self) -> Vec<f64> {
        self.bounds.clone()
    }
    /// 每外心是否使用展开式精化，0/1。
    #[wasm_bindgen(getter,js_name=exactPaths)]
    pub fn exact_paths(&self) -> Vec<u8> {
        self.exact.clone()
    }
    /// 每primal无向边一个：0有限段、1射线、2整直线。
    #[wasm_bindgen(getter,js_name=edgeKinds)]
    pub fn edge_kinds(&self) -> Vec<u8> {
        self.kinds.clone()
    }
    /// 每边两个外心索号；射线只用首个，整线都为u32::MAX。
    #[wasm_bindgen(getter,js_name=edgeVertices)]
    pub fn edge_vertices(&self) -> Vec<u32> {
        self.edge_vertices.clone()
    }
    /// 每边XY方向，m；仅射线/整线有效，有限段为0；参数t无量纲。
    #[wasm_bindgen(getter,js_name=edgeDirections)]
    pub fn edge_directions(&self) -> Vec<f64> {
        self.directions.clone()
    }
    /// 每边XY起点，m；仅整线有效，其余为0，不代表真实零点。
    #[wasm_bindgen(getter,js_name=lineOrigins)]
    pub fn line_origins(&self) -> Vec<f64> {
        self.origins.clone()
    }
    /// 每边是否精确共圆零长，0/1；不依靠两个舍入外心是否相同。
    #[wasm_bindgen(getter,js_name=zeroLengths)]
    pub fn zero_lengths(&self) -> Vec<u8> {
        self.zero.clone()
    }
    /// 每原站点累计有向边数，站点仅在primal中一份。
    #[wasm_bindgen(getter,js_name=cellEnds)]
    pub fn cell_ends(&self) -> Vec<u32> {
        self.cell_ends.clone()
    }
    /// 每站点：0全平面、1无界、2有限闭环。
    #[wasm_bindgen(getter,js_name=cellKinds)]
    pub fn cell_kinds(&self) -> Vec<u8> {
        self.cell_kinds.clone()
    }
    /// 每有向关联两个u32：对偶边索号/反向标记0或1；按单元CCW。
    #[wasm_bindgen(getter)]
    pub fn incidences(&self) -> Vec<u32> {
        self.incidences.clone()
    }
    /// 一份primal+dual数组总字节数，含所有getter各一次，不含Owner/重复getter副本。
    #[wasm_bindgen(getter,js_name=outputBytes)]
    pub fn output_bytes(&self) -> u32 {
        self.bytes
    }
}
pub(super) fn snapshot(owner: &Delaunay2, limit: f64) -> Result<VoronoiResult, String> {
    let limit = count(limit)?;
    let native = owner
        .voronoi()
        .snapshot(limit as usize / 4)
        .map_err(|e| format!("{e}"))?;
    let primal = result::from_snapshot(native.primal, limit)?;
    // 两个u32端点、方向/整线起点各XY、kind/zero各u8；外心2+4个f64及精化标志。
    let sizes = [
        (native.vertices.len(), 49usize),
        (native.dual_edges.len(), 42),
        (native.cell_ends.len(), 5),
        (native.incidences.len(), 8),
    ];
    let bytes = sizes
        .into_iter()
        .try_fold(primal.output_bytes() as usize, |a, (n, s)| {
            a.checked_add(n.checked_mul(s)?)
        })
        .ok_or("Voronoi output: size overflow")?;
    if bytes > limit as usize {
        return Err("Voronoi output: Capacity".into());
    }
    let mut out = VoronoiResult {
        primal: Some(primal),
        vertices: vec![],
        bounds: vec![],
        exact: vec![],
        kinds: vec![],
        edge_vertices: vec![],
        directions: vec![],
        origins: vec![],
        zero: vec![],
        cell_ends: native.cell_ends,
        cell_kinds: native
            .cell_kinds
            .into_iter()
            .map(|k| match k {
                VoronoiCellKind::WholePlane => 0,
                VoronoiCellKind::Unbounded => 1,
                VoronoiCellKind::Bounded => 2,
            })
            .collect(),
        incidences: native
            .incidences
            .into_iter()
            .flat_map(|i| [i.edge, u32::from(i.reversed)])
            .collect(),
        revision: owner.revision().raw(),
        bytes: bytes as u32,
    };
    for v in native.vertices {
        out.vertices.extend([v.point_m.x, v.point_m.y]);
        out.bounds
            .extend(v.bounds_m.into_iter().flat_map(|b| [b.lower(), b.upper()]));
        out.exact.push(u8::from(v.used_exact_path));
    }
    for edge in native.dual_edges {
        out.zero.push(u8::from(edge.zero_length));
        let (kind, indices, direction, origin) = match edge.geometry {
            G::Segment { vertices } => (0, vertices, [0., 0.], [0., 0.]),
            G::Ray {
                vertex,
                direction_m,
            } => (
                1,
                [vertex, u32::MAX],
                [direction_m.x, direction_m.y],
                [0., 0.],
            ),
            G::Line {
                origin_m,
                direction_m,
            } => (
                2,
                [u32::MAX; 2],
                [direction_m.x, direction_m.y],
                [origin_m.x, origin_m.y],
            ),
        };
        out.kinds.push(kind);
        out.edge_vertices.extend(indices);
        out.directions.extend(direction);
        out.origins.extend(origin);
    }
    Ok(out)
}
