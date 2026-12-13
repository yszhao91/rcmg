//! 三段来源按原Owner打包：原材料→规范材料→生成轮廓→最终净边界。
use super::{PlanarRegionResult, result};
use rcmg_curve::offset::stroke::StrokePieceSource;
use rcmg_topo::polygon::PolygonOffsetResult;
use wasm_bindgen::prelude::*;
/// 归一材料仍为原PlanarRegionResult，不另造多边形/区域模型。
#[wasm_bindgen]
pub struct PlanarOffsetResult {
    material: Option<PlanarRegionResult>,
    normalized: Option<PlanarRegionResult>,
    coordinates: Vec<f64>,
    ends: Vec<u32>,
    paths: Vec<u32>,
    kinds: Vec<u8>,
    indices: Vec<u32>,
    bytes: u32,
}
#[wasm_bindgen]
impl PlanarOffsetResult {
    /// 最终材料一次转移；非零偏移/笔划operand1指生成片，operand0指规范材料。
    #[wasm_bindgen(js_name=takeMaterial)]
    pub fn take_material(&mut self) -> Result<PlanarRegionResult, JsValue> {
        self.material
            .take()
            .ok_or_else(|| JsValue::from_str("Offset material already taken"))
    }
    /// 规范化输入一次转移，边来源指原作者环；stroke为定义上的空输入材料。
    #[wasm_bindgen(js_name=takeNormalizedInput)]
    pub fn take_normalized_input(&mut self) -> Result<PlanarRegionResult, JsValue> {
        self.normalized
            .take()
            .ok_or_else(|| JsValue::from_str("Offset normalized input already taken"))
    }
    /// 所有生成片的平铺XY，m；不冒充净边界。
    #[wasm_bindgen(getter,js_name=generatedCoordinates)]
    pub fn generated_coordinates(&self) -> Vec<f64> {
        self.coordinates.clone()
    }
    /// 每生成片累计顶点数，不重复闭合首点。
    #[wasm_bindgen(getter,js_name=generatedEnds)]
    pub fn generated_ends(&self) -> Vec<u32> {
        self.ends.clone()
    }
    /// 每生成片的原路径下标；offset指规范化输入边界序号，stroke指原路径序号。
    #[wasm_bindgen(getter,js_name=generatedPaths)]
    pub fn generated_paths(&self) -> Vec<u32> {
        self.paths.clone()
    }
    /// 每生成边来源种类：0原边、1拐角、2端帽，与生成顶点等长。
    #[wasm_bindgen(getter,js_name=generatedSourceKinds)]
    pub fn generated_source_kinds(&self) -> Vec<u8> {
        self.kinds.clone()
    }
    /// 每生成边的原边起点/拐点/有效端点下标，对应上项种类。
    #[wasm_bindgen(getter,js_name=generatedSourceIndices)]
    pub fn generated_source_indices(&self) -> Vec<u32> {
        self.indices.clone()
    }
    /// 所有材料/生成数组各一次总字节，不含临时内存或重复getter。
    #[wasm_bindgen(getter,js_name=outputBytes)]
    pub fn output_bytes(&self) -> u32 {
        self.bytes
    }
}
pub(super) fn pack(owner: PolygonOffsetResult, limit: u32) -> Result<PlanarOffsetResult, String> {
    let mut vertices = 0usize;
    for p in &owner.generated {
        if p.piece.sources.len() != p.piece.polygon.vertices.len() {
            return Err("offset: invalid generated source rows".into());
        }
        vertices = vertices
            .checked_add(p.piece.polygon.vertices.len())
            .ok_or("offset: output size overflow")?;
    }
    let extra = vertices
        .checked_mul(21)
        .and_then(|n| {
            owner
                .generated
                .len()
                .checked_mul(8)
                .and_then(|m| n.checked_add(m))
        })
        .ok_or("offset: output size overflow")?;
    if extra > limit as usize {
        return Err("offset: output arrays exceeded".into());
    }
    let material = result::pack(owner.polygons, limit - extra as u32)?;
    let normalized = result::pack(
        owner.normalized_input,
        limit - extra as u32 - material.output_bytes(),
    )?;
    let bytes = extra as u32 + material.output_bytes() + normalized.output_bytes();
    let mut output = PlanarOffsetResult {
        material: Some(material),
        normalized: Some(normalized),
        coordinates: Vec::with_capacity(vertices * 2),
        ends: Vec::with_capacity(owner.generated.len()),
        paths: Vec::with_capacity(owner.generated.len()),
        kinds: Vec::with_capacity(vertices),
        indices: Vec::with_capacity(vertices),
        bytes,
    };
    for p in owner.generated {
        output
            .paths
            .push(u32::try_from(p.path).map_err(|_| "offset: path index overflow")?);
        output.coordinates.extend(
            p.piece
                .polygon
                .vertices
                .into_iter()
                .flat_map(|v| [v.x, v.y]),
        );
        output.ends.push(
            u32::try_from(output.coordinates.len() / 2)
                .map_err(|_| "offset: vertex index overflow")?,
        );
        for source in p.piece.sources {
            let (kind, index) = match source {
                StrokePieceSource::Edge(i) => (0, i),
                StrokePieceSource::Join(i) => (1, i),
                StrokePieceSource::Cap(i) => (2, i),
            };
            output.kinds.push(kind);
            output
                .indices
                .push(u32::try_from(index).map_err(|_| "offset: source index overflow")?);
        }
    }
    Ok(output)
}
