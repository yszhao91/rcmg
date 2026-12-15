//! JavaScript 只负责数组合同和错误传递，不持有第二套几何算法。
pub mod arcs;
mod batch;
mod curves;
pub mod delaunay;
mod geometry;
mod limits;
mod matrix;
pub mod planar;
mod polynomial;
pub mod sketch;
mod spatial;

#[cfg(test)]
mod labs_tests;

use wasm_bindgen::prelude::*;

/// 四个 XYZ 端点按顺序平铺；容差为绝对长度、相对、弧度、无量纲参数。
/// 返回 `[t1,t2,p1x,p1y,p1z,p2x,p2y,p2z,d2下界,d2上界,坐标误差界]`。
/// 坐标单位由调用方统一；平方距离不是拓扑相交判定，数值拒绝转为异常。
#[wasm_bindgen(js_name = segmentClosestPair)]
pub fn segment_closest_pair(endpoints: &[f64], tolerance: &[f64]) -> Result<Vec<f64>, JsValue> {
    geometry::segment_closest_pair(endpoints, tolerance).map_err(|error| JsValue::from_str(&error))
}

/// 平铺 XY 与每环累计顶点数（外环在先、随后孔环），返回原顶点索引三元组。
/// distance_tolerance 与坐标同单位；max_work 是原内核的高层工作项预算，不是毫秒。
/// 同步调用；大任务应由调用方放入 Web Worker，单次后端原子操作不可中断。
#[wasm_bindgen(js_name = triangulatePolygon)]
pub fn triangulate_polygon(
    coordinates: &[f64],
    ring_ends: &[u32],
    distance_tolerance: f64,
    max_work: u32,
) -> Result<Vec<u32>, JsValue> {
    geometry::triangulate_polygon(coordinates, ring_ends, distance_tolerance, max_work)
        .map_err(|error| JsValue::from_str(&error))
}

/// 列主序 4×4 矩阵乘平铺 XYZW，返回同布局；不自动执行透视除法。
/// 最多 65536 个向量。预算为输入标量数＋输出标量数＋原核调用数，非指令数。
#[wasm_bindgen(js_name = transformPoints4)]
pub fn transform_points4(
    matrix: &[f64],
    points: &[f64],
    max_work: u32,
) -> Result<Vec<f64>, JsValue> {
    matrix::transform_points4(matrix, points, max_work).map_err(|error| JsValue::from_str(&error))
}

/// 四个 XYZ 控制点表示三次 Bezier；参数在 `[0,1]`，输出平铺 XYZ。
/// 复用原 f64 NURBS 求值，最多 65536 点；预算同 transformPoints4，不包括传输副本。
#[wasm_bindgen(js_name = sampleBezier3)]
pub fn sample_bezier3(
    controls: &[f64],
    parameters: &[f64],
    max_work: u32,
) -> Result<Vec<f64>, JsValue> {
    curves::sample_bezier3(controls, parameters, max_work)
        .map_err(|error| JsValue::from_str(&error))
}

/// 原 f32 BVH 的 f64 传输接口；输入平铺 minXYZ/maxXYZ，最多 4096 盒。
/// 坐标必须可无损转 f32 且绝对值不超过 f32::MAX/4；不暗中改变空间数据。
/// 输出头 `[节点数,命中数,访问节点数,候选数]`，随后每节点九值
/// `[minXYZ,maxXYZ,left,right,id]`，内部 id=-1，单物体叶 left/right=-1，最后命中原输入 id。
/// 预算只约束原查询；Median 构造是有输入上限的同步原子步骤，大任务宜在 Worker 调用。
#[wasm_bindgen(js_name = queryBvh)]
pub fn query_bvh(
    bounds: &[f64],
    query: &[f64],
    max_nodes: u32,
    max_candidates: u32,
) -> Result<Vec<f64>, JsValue> {
    spatial::query_bvh(bounds, query, max_nodes, max_candidates)
        .map_err(|error| JsValue::from_str(&error))
}

/// 升幂系数（最多八次），闭区间二值，容差 `[参数,残差,重数诊断系数]`，深度 1..=128。
/// 输出头 `[终止0收敛/1深度限制,互异根数,细分数,区间数]`，随后每区间
/// `[lower,upper,estimate,residual,multiplicity]`。受限区间可含多根；重数是原核估计。
/// 原精确符号求根仍受展开式容量与 2000000 分量操作预算约束，拒绝直接抛出。
#[wasm_bindgen(js_name = isolatePolynomialRoots)]
pub fn isolate_polynomial_roots(
    coefficients: &[f64],
    interval: &[f64],
    tolerances: &[f64],
    max_depth: u32,
) -> Result<Vec<f64>, JsValue> {
    polynomial::isolate_roots(coefficients, interval, tolerances, max_depth)
        .map_err(|error| JsValue::from_str(&error))
}

/// 对升幂系数调用原多项式求值核，返回每个参数的 y；最多八次、65536 个样本。
/// 预算同 transformPoints4；有限输入导致非有限输出时也拒绝，不返回伪造的曲线点。
#[wasm_bindgen(js_name = samplePolynomial)]
pub fn sample_polynomial(
    coefficients: &[f64],
    parameters: &[f64],
    max_work: u32,
) -> Result<Vec<f64>, JsValue> {
    polynomial::sample(coefficients, parameters, max_work)
        .map_err(|error| JsValue::from_str(&error))
}
