//! 多边法兰选择边的确定性拓扑链排序。

extern crate alloc;

use alloc::{collections::BTreeSet, string::String, vec, vec::Vec};
use core::fmt;

use rcmg_core::XYZ;

/// 一条尚未排序的稳定直边。
#[derive(Debug, Clone, PartialEq)]
pub struct SheetMetalChainEdgeInput {
    #[doc = "调用方提供的稳定边标识。"]
    pub id: String,
    #[doc = "输入边的起点。"]
    pub start: XYZ<f32>,
    #[doc = "输入边的终点。"]
    pub end: XYZ<f32>,
}

/// 按链方向规范化后的稳定边。
#[derive(Debug, Clone, PartialEq)]
pub struct OrderedSheetMetalChainEdge {
    #[doc = "源边的稳定标识。"]
    pub id: String,
    #[doc = "按链遍历方向排列的起点。"]
    pub start: XYZ<f32>,
    #[doc = "按链遍历方向排列的终点。"]
    pub end: XYZ<f32>,
    #[doc = "链方向是否与源边方向相反。"]
    pub source_reversed: bool,
    #[doc = "规范化起点在链顶点表中的索引。"]
    pub start_vertex: usize,
    #[doc = "规范化终点在链顶点表中的索引。"]
    pub end_vertex: usize,
}

/// 两条连续边之间的制造角点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SheetMetalChainCorner {
    #[doc = "两条相邻链边共享的角点。"]
    pub point: XYZ<f32>,
    #[doc = "进入该角点的有序边索引。"]
    pub incoming_edge: usize,
    #[doc = "离开该角点的有序边索引。"]
    pub outgoing_edge: usize,
}

/// 一个无分支开链或闭环。
#[derive(Debug, Clone, PartialEq)]
pub struct OrderedSheetMetalEdgeChain {
    #[doc = "按连续遍历顺序排列的边。"]
    pub edges: Vec<OrderedSheetMetalChainEdge>,
    #[doc = "相邻边之间的角点记录。"]
    pub corners: Vec<SheetMetalChainCorner>,
    #[doc = "链首尾是否连接形成闭环。"]
    pub closed: bool,
}

/// 钣金边链规范化失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetMetalEdgeChainError {
    #[doc = "几何容差不是有限正数。"]
    InvalidTolerance,
    #[doc = "输入边集合为空。"]
    EmptyInput,
    #[doc = "至少一条边包含非有限坐标。"]
    NonFinite,
    #[doc = "给定索引的边长度不超过容差。"]
    DegenerateEdge(usize),
    #[doc = "给定索引的边没有稳定标识。"]
    EmptyId(usize),
    #[doc = "给定索引的边标识与先前边重复。"]
    DuplicateId(usize),
    #[doc = "给定索引的边几何与先前边重复。"]
    DuplicateGeometry(usize),
    #[doc = "给定顶点索引连接超过两条边，形成分叉。"]
    BranchedVertex(usize),
    #[doc = "输入图无法遍历为一条连续开放链或闭环。"]
    Traversal,
}

impl fmt::Display for SheetMetalEdgeChainError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTolerance => formatter.write_str("多边法兰链容差必须为有限正数"),
            Self::EmptyInput => formatter.write_str("多边法兰链至少需要一条边"),
            Self::NonFinite => formatter.write_str("多边法兰链包含非有限坐标"),
            Self::DegenerateEdge(index) => write!(formatter, "多边法兰第 {index} 条边退化"),
            Self::EmptyId(index) => write!(formatter, "多边法兰第 {index} 条边缺少稳定 ID"),
            Self::DuplicateId(index) => write!(formatter, "多边法兰第 {index} 条边 ID 重复"),
            Self::DuplicateGeometry(index) => {
                write!(formatter, "多边法兰第 {index} 条边与已有边几何重复")
            }
            Self::BranchedVertex(index) => write!(
                formatter,
                "多边法兰端点 {index} 形成分支，不能定义单一法兰链"
            ),
            Self::Traversal => formatter.write_str("多边法兰链遍历未覆盖全部边"),
        }
    }
}

impl std::error::Error for SheetMetalEdgeChainError {}

/// 把任意选择顺序的边拆分并规范化为确定性无分支链集合。
pub fn order_sheet_metal_edge_chains(
    inputs: &[SheetMetalChainEdgeInput],
    tolerance: f32,
) -> Result<Vec<OrderedSheetMetalEdgeChain>, SheetMetalEdgeChainError> {
    validate(inputs, tolerance)?;
    let mut vertices = Vec::<XYZ<f32>>::new();
    let mut endpoints = vec![(usize::MAX, usize::MAX); inputs.len()];
    let mut processing = (0..inputs.len()).collect::<Vec<_>>();
    processing.sort_by(|left, right| inputs[*left].id.cmp(&inputs[*right].id));
    for input_index in processing {
        let edge = &inputs[input_index];
        let start = vertex_index(&mut vertices, edge.start, tolerance);
        let end = vertex_index(&mut vertices, edge.end, tolerance);
        if endpoints.iter().any(|pair: &(usize, usize)| {
            pair.0 != usize::MAX && (pair.0 == start && pair.1 == end)
                || (pair.0 == end && pair.1 == start)
        }) {
            return Err(SheetMetalEdgeChainError::DuplicateGeometry(input_index));
        }
        endpoints[input_index] = (start, end);
    }
    let mut adjacency = vec![Vec::<usize>::new(); vertices.len()];
    for (index, (start, end)) in endpoints.iter().copied().enumerate() {
        adjacency[start].push(index);
        adjacency[end].push(index);
    }
    if let Some((index, _)) = adjacency
        .iter()
        .enumerate()
        .find(|(_, edges)| edges.len() > 2)
    {
        return Err(SheetMetalEdgeChainError::BranchedVertex(index));
    }
    let mut remaining = (0..inputs.len()).collect::<BTreeSet<_>>();
    let mut chains = Vec::new();
    while let Some(seed) = remaining.iter().next().copied() {
        let component = component_edges(seed, &endpoints, &adjacency);
        let start = chain_start(&component, &endpoints, &adjacency);
        let closed = component.iter().all(|edge| {
            let (a, b) = endpoints[*edge];
            adjacency[a].len() == 2 && adjacency[b].len() == 2
        });
        let edges = traverse(start, &component, inputs, &endpoints, &adjacency)?;
        if edges.len() != component.len() {
            return Err(SheetMetalEdgeChainError::Traversal);
        }
        for edge in &component {
            remaining.remove(edge);
        }
        let corners = chain_corners(&edges, closed);
        chains.push(OrderedSheetMetalEdgeChain {
            edges,
            corners,
            closed,
        });
    }
    chains.sort_by(|left, right| chain_key(left).cmp(&chain_key(right)));
    Ok(chains)
}

fn traverse(
    start: usize,
    component: &BTreeSet<usize>,
    inputs: &[SheetMetalChainEdgeInput],
    endpoints: &[(usize, usize)],
    adjacency: &[Vec<usize>],
) -> Result<Vec<OrderedSheetMetalChainEdge>, SheetMetalEdgeChainError> {
    let mut unused = component.clone();
    let mut current = start;
    let mut output = Vec::new();
    while !unused.is_empty() {
        let mut candidates = adjacency[current]
            .iter()
            .copied()
            .filter(|edge| unused.contains(edge))
            .collect::<Vec<_>>();
        candidates.sort_by(|left, right| inputs[*left].id.cmp(&inputs[*right].id));
        let Some(edge_index) = candidates.first().copied() else {
            break;
        };
        let (a, b) = endpoints[edge_index];
        let reversed = b == current;
        let next = if reversed { a } else { b };
        let source = &inputs[edge_index];
        output.push(OrderedSheetMetalChainEdge {
            id: source.id.clone(),
            start: if reversed { source.end } else { source.start },
            end: if reversed { source.start } else { source.end },
            source_reversed: reversed,
            start_vertex: current,
            end_vertex: next,
        });
        unused.remove(&edge_index);
        current = next;
    }
    if unused.is_empty() {
        Ok(output)
    } else {
        Err(SheetMetalEdgeChainError::Traversal)
    }
}

fn chain_corners(edges: &[OrderedSheetMetalChainEdge], closed: bool) -> Vec<SheetMetalChainCorner> {
    let count = if closed {
        edges.len()
    } else {
        edges.len().saturating_sub(1)
    };
    (0..count)
        .map(|index| {
            let next = (index + 1) % edges.len();
            SheetMetalChainCorner {
                point: (edges[index].end + edges[next].start) * 0.5,
                incoming_edge: index,
                outgoing_edge: next,
            }
        })
        .collect()
}

fn component_edges(
    seed: usize,
    endpoints: &[(usize, usize)],
    adjacency: &[Vec<usize>],
) -> BTreeSet<usize> {
    let mut result = BTreeSet::new();
    let mut pending = vec![seed];
    while let Some(edge) = pending.pop() {
        if !result.insert(edge) {
            continue;
        }
        let (a, b) = endpoints[edge];
        for vertex in [a, b] {
            for next in &adjacency[vertex] {
                if !result.contains(next) {
                    pending.push(*next);
                }
            }
        }
    }
    result
}
fn chain_start(
    component: &BTreeSet<usize>,
    endpoints: &[(usize, usize)],
    adjacency: &[Vec<usize>],
) -> usize {
    component
        .iter()
        .flat_map(|edge| {
            let (a, b) = endpoints[*edge];
            [a, b]
        })
        .filter(|vertex| adjacency[*vertex].len() == 1)
        .min()
        .unwrap_or_else(|| {
            component
                .iter()
                .flat_map(|edge| {
                    let (a, b) = endpoints[*edge];
                    [a, b]
                })
                .min()
                .unwrap_or(0)
        })
}
fn chain_key(chain: &OrderedSheetMetalEdgeChain) -> (&str, usize) {
    (
        chain
            .edges
            .first()
            .map(|edge| edge.id.as_str())
            .unwrap_or(""),
        chain.edges.len(),
    )
}
fn vertex_index(vertices: &mut Vec<XYZ<f32>>, point: XYZ<f32>, tolerance: f32) -> usize {
    if let Some(index) = vertices
        .iter()
        .position(|item| (*item - point).length() <= tolerance)
    {
        vertices[index] = (vertices[index] + point) * 0.5;
        index
    } else {
        vertices.push(point);
        vertices.len() - 1
    }
}
fn validate(
    inputs: &[SheetMetalChainEdgeInput],
    tolerance: f32,
) -> Result<(), SheetMetalEdgeChainError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(SheetMetalEdgeChainError::InvalidTolerance);
    }
    if inputs.is_empty() {
        return Err(SheetMetalEdgeChainError::EmptyInput);
    }
    for (index, edge) in inputs.iter().enumerate() {
        if edge.id.trim().is_empty() {
            return Err(SheetMetalEdgeChainError::EmptyId(index));
        }
        if inputs[..index].iter().any(|item| item.id == edge.id) {
            return Err(SheetMetalEdgeChainError::DuplicateId(index));
        }
        if !finite(edge.start) || !finite(edge.end) {
            return Err(SheetMetalEdgeChainError::NonFinite);
        }
        if (edge.end - edge.start).length() <= tolerance {
            return Err(SheetMetalEdgeChainError::DegenerateEdge(index));
        }
    }
    Ok(())
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
