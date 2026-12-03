//! 请求内空间索引，保留原严格距离、首个匹配点、顶点位序和退化面过滤。
use super::{Face, TopologyMesh};
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_spatial::Triangle;

type Cell = [i64; 3];
#[derive(Default)]
struct VertexIndex {
    buckets: BTreeMap<Cell, Vec<usize>>,
    #[cfg(test)]
    comparisons: usize,
}

pub(super) fn build(triangles: &[Triangle], tolerance: f32) -> TopologyMesh {
    let threshold = tolerance * tolerance;
    let width = f64::from(tolerance).abs() * 2.0;
    // 极端数值保持原有行为；不能让整数饱和或NaN改变拓扑身份。
    if !threshold.is_finite()
        || threshold <= 0.0
        || !triangles
            .iter()
            .flat_map(|t| t.vertices)
            .all(|p| cell(p, width).is_some())
    {
        return linear(triangles, tolerance);
    }
    let mut mesh = TopologyMesh::new();
    let mut index = VertexIndex::default();
    for triangle in triangles {
        let vertices = triangle.vertices.map(|point| {
            index.insert(
                &mut mesh,
                point,
                cell(point, width).expect("已完整检查量化范围"),
                threshold,
            )
        });
        if vertices[0] != vertices[1] && vertices[1] != vertices[2] && vertices[2] != vertices[0] {
            mesh.faces
                .push(Face::new(vertices[0], vertices[1], vertices[2]));
        }
    }
    mesh
}

// 单元宽度2倍容差，27邻域覆盖原距离判断；2^40界限为f64除法保留充足舍入余量。
fn cell(point: XYZ<f32>, width: f64) -> Option<Cell> {
    let values = [point.x, point.y, point.z].map(|v| (f64::from(v) / width).floor());
    values
        .iter()
        .all(|v| v.is_finite() && v.abs() <= (1_u64 << 40) as f64)
        .then(|| values.map(|v| v as i64))
}

impl VertexIndex {
    fn insert(
        &mut self,
        mesh: &mut TopologyMesh,
        point: XYZ<f32>,
        key: Cell,
        threshold: f32,
    ) -> usize {
        let mut first = None;
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    if let Some(candidates) =
                        self.buckets.get(&[key[0] + x, key[1] + y, key[2] + z])
                    {
                        for &index in candidates {
                            if first.is_some_and(|earlier| index >= earlier) {
                                continue;
                            }
                            #[cfg(test)]
                            {
                                self.comparisons += 1;
                            }
                            let v = mesh.vertices[index];
                            // 与旧实现同一f32表达式和严格小于，不改为最近点或传递聚类。
                            let squared = (v.x - point.x).powi(2)
                                + (v.y - point.y).powi(2)
                                + (v.z - point.z).powi(2);
                            if squared < threshold {
                                first = Some(index);
                            }
                        }
                    }
                }
            }
        }
        if let Some(index) = first {
            return index;
        }
        let index = mesh.vertices.len();
        mesh.vertices.push(point);
        self.buckets.entry(key).or_default().push(index);
        index
    }
}

fn linear(triangles: &[Triangle], tolerance: f32) -> TopologyMesh {
    let mut mesh = TopologyMesh::new();
    for triangle in triangles {
        let [a, b, c] = triangle
            .vertices
            .map(|v| mesh.add_or_find_vertex(v, tolerance));
        if a != b && b != c && c != a {
            mesh.faces.push(Face::new(a, b, c));
        }
    }
    mesh
}

#[cfg(test)]
#[path = "weld_tests.rs"]
mod tests;
