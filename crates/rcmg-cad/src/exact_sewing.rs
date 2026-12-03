//! 精确面片集合的容差缝合与闭合流形验证。

extern crate alloc;

use alloc::{collections::BTreeMap, string::String, vec::Vec};
use core::fmt;
use rcmg_core::XYZ;

/// 等待缝合的有向面片。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactSewingFace {
    /// 面片稳定来源。
    pub source_names: Vec<String>,
    /// 有向外环顶点，不重复首点。
    pub boundary: Vec<XYZ<f32>>,
}

/// 缝合后的一条规范拓扑边。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactSewnEdge {
    /// 较小的规范顶点索引。
    pub first_vertex: usize,
    /// 较大的规范顶点索引。
    pub second_vertex: usize,
    /// 第一张邻接面。
    pub first_face: usize,
    /// 第二张邻接面。
    pub second_face: usize,
}

/// 已缝合且通过闭合二流形验证的面片拓扑。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactSewnTopology {
    /// 合并后的规范顶点。
    pub vertices: Vec<XYZ<f32>>,
    /// 每张面的有向顶点索引环。
    pub faces: Vec<Vec<usize>>,
    /// 每条边及其两张邻接面。
    pub edges: Vec<ExactSewnEdge>,
    /// 与 `faces` 一一对应的来源。
    pub face_sources: Vec<Vec<String>>,
}

/// 缝合失败原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactSewingError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 没有输入面片。
    EmptyInput,
    /// 面片来源为空。
    MissingSource,
    /// 面片包含非有限坐标。
    NonFiniteGeometry,
    /// 面片少于三个顶点或包含退化边。
    DegenerateFace {
        #[doc = "相关面的标识符。"]
        face: usize,
    },
    /// 规范边只属于一张面，结果存在开口。
    OpenBoundary {
        /// 边的起点索引。
        first_vertex: usize,
        /// 边的终点索引。
        second_vertex: usize,
    },
    /// 规范边属于超过两张面。
    NonManifoldEdge {
        /// 边的起点索引。
        first_vertex: usize,
        /// 边的终点索引。
        second_vertex: usize,
        /// 使用该边的面数。
        face_count: usize,
    },
    /// 两张邻接面以相同方向使用共享边。
    InconsistentOrientation {
        /// 边的起点索引。
        first_vertex: usize,
        /// 边的终点索引。
        second_vertex: usize,
    },
}

impl fmt::Display for ExactSewingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTolerance => formatter.write_str("缝合容差必须是有限正数"),
            Self::EmptyInput => formatter.write_str("缝合至少需要一张面"),
            Self::MissingSource => formatter.write_str("缝合面片缺少稳定来源"),
            Self::NonFiniteGeometry => formatter.write_str("缝合面片包含非有限坐标"),
            Self::DegenerateFace { face } => write!(formatter, "缝合面 {face} 退化"),
            Self::OpenBoundary {
                first_vertex,
                second_vertex,
            } => write!(
                formatter,
                "规范边 {first_vertex}-{second_vertex} 形成开口边界"
            ),
            Self::NonManifoldEdge {
                first_vertex,
                second_vertex,
                face_count,
            } => write!(
                formatter,
                "规范边 {first_vertex}-{second_vertex} 被 {face_count} 张面共享"
            ),
            Self::InconsistentOrientation {
                first_vertex,
                second_vertex,
            } => write!(
                formatter,
                "规范边 {first_vertex}-{second_vertex} 的邻接面方向不一致"
            ),
        }
    }
}

/// 按容差缝合面片，并要求结果是闭合、定向一致的二流形。
pub fn sew_exact_faces(
    faces: &[ExactSewingFace],
    tolerance: f32,
) -> Result<ExactSewnTopology, ExactSewingError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(ExactSewingError::InvalidTolerance);
    }
    if faces.is_empty() {
        return Err(ExactSewingError::EmptyInput);
    }
    if faces.iter().any(|face| face.source_names.is_empty()) {
        return Err(ExactSewingError::MissingSource);
    }
    let mut vertices = Vec::new();
    let mut indexed_faces = Vec::with_capacity(faces.len());
    let mut uses = BTreeMap::<(usize, usize), Vec<(usize, bool)>>::new();
    for (face_index, face) in faces.iter().enumerate() {
        if face.boundary.len() < 3 || face.boundary.iter().any(|point| !finite(*point)) {
            return Err(if face.boundary.iter().any(|point| !finite(*point)) {
                ExactSewingError::NonFiniteGeometry
            } else {
                ExactSewingError::DegenerateFace { face: face_index }
            });
        }
        let mut indices = Vec::with_capacity(face.boundary.len());
        for point in &face.boundary {
            indices.push(vertex_index(&mut vertices, *point, tolerance));
        }
        remove_closing_duplicate(&mut indices);
        if indices.len() < 3 {
            return Err(ExactSewingError::DegenerateFace { face: face_index });
        }
        for index in 0..indices.len() {
            let start = indices[index];
            let end = indices[(index + 1) % indices.len()];
            if start == end {
                return Err(ExactSewingError::DegenerateFace { face: face_index });
            }
            let key = if start < end {
                (start, end)
            } else {
                (end, start)
            };
            uses.entry(key).or_default().push((face_index, start < end));
        }
        indexed_faces.push(indices);
    }
    let mut edges = Vec::with_capacity(uses.len());
    for ((first_vertex, second_vertex), adjacent) in uses {
        match adjacent.as_slice() {
            [_] => {
                return Err(ExactSewingError::OpenBoundary {
                    first_vertex,
                    second_vertex,
                });
            }
            [first, second] if first.1 == second.1 => {
                return Err(ExactSewingError::InconsistentOrientation {
                    first_vertex,
                    second_vertex,
                });
            }
            [first, second] => edges.push(ExactSewnEdge {
                first_vertex,
                second_vertex,
                first_face: first.0,
                second_face: second.0,
            }),
            values => {
                return Err(ExactSewingError::NonManifoldEdge {
                    first_vertex,
                    second_vertex,
                    face_count: values.len(),
                });
            }
        }
    }
    Ok(ExactSewnTopology {
        vertices,
        faces: indexed_faces,
        edges,
        face_sources: faces.iter().map(|face| face.source_names.clone()).collect(),
    })
}

fn vertex_index(vertices: &mut Vec<XYZ<f32>>, point: XYZ<f32>, tolerance: f32) -> usize {
    if let Some(index) = vertices
        .iter()
        .position(|existing| distance(*existing, point) <= tolerance)
    {
        index
    } else {
        vertices.push(point);
        vertices.len() - 1
    }
}

fn remove_closing_duplicate(indices: &mut Vec<usize>) {
    if indices.len() > 1 && indices.first() == indices.last() {
        indices.pop();
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

fn distance(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    let delta = a - b;
    (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt()
}
