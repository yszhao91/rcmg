//! 经典 MC 分类和插值正文；业务域只提供场采样。
use super::{
    IsosurfaceError as Error, IsosurfaceOptions, ScalarGrid, cache::EdgeCache, table::TRIANGLES,
    validation,
};
use crate::IndexedTriangleMesh;
use alloc::vec::Vec;

const CORNERS: [[usize; 3]; 8] = [
    [0, 0, 0],
    [1, 0, 0],
    [1, 1, 0],
    [0, 1, 0],
    [0, 0, 1],
    [1, 0, 1],
    [1, 1, 1],
    [0, 1, 1],
];
const EDGES: [[usize; 2]; 12] = [
    [0, 1],
    [1, 2],
    [3, 2],
    [0, 3],
    [4, 5],
    [5, 6],
    [7, 6],
    [4, 7],
    [0, 4],
    [1, 5],
    [2, 6],
    [3, 7],
];

/// 从完整标量网格提取索引三角网格。边上做线性插值，内部采用经典 MC 表。
///
/// 等值顶点共用一个采样点身份；零面积三角形不输出。算法不提供鞍点歧义的
/// MC33 拓扑保证。输出使用现有 f32 网格合同，不能替代 CAD 精确曲面。
/// f32 舍入后的零面积面会过滤，可能留下未被面使用的顶点；不承诺顶点紧致或
/// 小于输出 ULP 的薄特征保真，消费者不能用顶点数量推断有效面数量。
pub fn marching_cubes(
    grid: ScalarGrid<'_>,
    options: IsosurfaceOptions,
) -> Result<IndexedTriangleMesh, Error> {
    validation::validate(grid, options)?;
    let [nx, ny, nz] = grid.dimensions;
    let mut cache = EdgeCache::new(nx, ny)?;
    let mut mesh = IndexedTriangleMesh {
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    for z in 0..nz - 1 {
        cache.advance(z);
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                let points = CORNERS.map(|c| [x + c[0], y + c[1], z + c[2]]);
                let values = points.map(|p| grid.values[(p[2] * ny + p[1]) * nx + p[0]]);
                let case = values.iter().enumerate().fold(0usize, |mask, (i, value)| {
                    mask | (usize::from(*value < options.iso_level) << i)
                });
                let row = &TRIANGLES[case];
                for triangle in row.as_chunks::<3>().0 {
                    if triangle[0] < 0 {
                        break;
                    }
                    let mut indices = [0; 3];
                    for (index, edge) in indices.iter_mut().zip(triangle) {
                        let [a, b] = EDGES[*edge as usize];
                        *index = vertex(
                            [points[a], points[b]],
                            [values[a], values[b]],
                            options,
                            &mut cache,
                            &mut mesh.vertices,
                        )?;
                    }
                    if nondegenerate(indices, &mesh.vertices) {
                        // 上游表面朝低值侧；公开合同要求朝高值侧，统一翻转一次。
                        indices.swap(1, 2);
                        push(&mut mesh.triangles, indices, options.limits.max_triangles)?;
                    }
                }
            }
        }
    }
    Ok(mesh)
}

fn vertex(
    points: [[usize; 3]; 2],
    values: [f32; 2],
    options: IsosurfaceOptions,
    cache: &mut EdgeCache,
    vertices: &mut Vec<[f32; 3]>,
) -> Result<usize, Error> {
    let endpoint = values.iter().position(|&v| v == options.iso_level);
    let axis = (0..3)
        .find(|&axis| points[0][axis] != points[1][axis])
        .unwrap();
    let (position, kind) = endpoint.map_or((points[0], axis), |i| (points[i], 3));
    let slot = cache.slot(position, kind);
    if let Some(index) = cache.get(slot) {
        return Ok(index);
    }
    // f64 差值避免两个有限 f32 极值相减溢出；方向总沿坐标正轴，保证跨单元同序。
    let t = (f64::from(options.iso_level) - f64::from(values[0]))
        / (f64::from(values[1]) - f64::from(values[0]));
    let mut point = [0.0; 3];
    for i in 0..3 {
        let local = points[0][i] as f64 + if i == axis { t } else { 0.0 };
        point[i] = (options.origin[i] + options.spacing[i] * local) as f32;
        if !point[i].is_finite() {
            return Err(Error::InvalidCoordinates);
        }
    }
    let index = vertices.len();
    push(vertices, point, options.limits.max_vertices)?;
    cache.set(slot, index);
    Ok(index)
}

fn nondegenerate(indices: [usize; 3], vertices: &[[f32; 3]]) -> bool {
    if indices[0] == indices[1] || indices[1] == indices[2] || indices[2] == indices[0] {
        return false;
    }
    let [a, b, c] = indices.map(|i| vertices[i].map(f64::from));
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    // 这里只过滤精确零面积，不以隐藏 epsilon 删除小特征。
    [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ]
    .iter()
    .any(|v| *v != 0.0)
}

fn push<T>(values: &mut Vec<T>, value: T, limit: usize) -> Result<(), Error> {
    if values.len() >= limit {
        return Err(Error::Capacity);
    }
    if values.len() == values.capacity() {
        let additional = values.capacity().max(32).min(limit - values.len());
        values
            .try_reserve_exact(additional)
            .map_err(|_| Error::Allocation)?;
    }
    values.push(value);
    Ok(())
}
