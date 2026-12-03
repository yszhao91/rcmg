//! IGES B-Rep 拓扑实体参数模型和严格游标解析。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use rcmg_core::{RcmgError, Result, XYZ};

use crate::iges::IgesEntity;

/// Type 504 中一条共享边的曲线和端点列表引用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgesEdgeEntry {
    /// 三维载体曲线 Directory Entry 引用。
    pub curve: i32,
    /// 起点 Type 502 顶点列表引用。
    pub start_vertex_list: i32,
    /// 起点在顶点列表中的 1-based 索引。
    pub start_vertex_index: usize,
    /// 终点 Type 502 顶点列表引用。
    pub end_vertex_list: i32,
    /// 终点在顶点列表中的 1-based 索引。
    pub end_vertex_index: usize,
}

/// Type 508 环边在参数曲面上的参数曲线引用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgesLoopPCurve {
    /// 参数曲线是否为基础曲面的等参数线。
    pub isoparametric: bool,
    /// 二维或三维参数曲线 Directory Entry 引用。
    pub curve: i32,
}

/// Type 508 中一次边或顶点使用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgesLoopUse {
    /// 为真时引用顶点列表，否则引用边列表。
    pub is_vertex: bool,
    /// Type 502 或 Type 504 列表引用。
    pub list: i32,
    /// 列表中的 1-based 子索引。
    pub index: usize,
    /// 是否沿列表元素的正向使用。
    pub forward: bool,
    /// 该面上与本次边使用关联的参数曲线。
    pub pcurves: Vec<IgesLoopPCurve>,
}

/// Type 514 中一张面的方向使用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgesOrientedFace {
    /// Type 510 面引用。
    pub face: i32,
    /// 面是否沿其正向用于壳。
    pub forward: bool,
}

/// Type 186 中一个壳的方向使用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgesOrientedShell {
    /// Type 514 壳引用。
    pub shell: i32,
    /// 壳是否沿其正向用于实体。
    pub forward: bool,
}

pub(crate) fn parse(
    entity_type: i32,
    form_number: i32,
    sequence: i32,
    values: &[&str],
) -> Result<IgesEntity> {
    let mut fields = Fields::new(values);
    let declared = fields.integer()?;
    if declared != entity_type {
        return Err(parse_error(format!("IGES 参数实体类型 {declared} 与目录 {entity_type} 不一致")));
    }
    match entity_type {
        502 => vertex_list(sequence, &mut fields),
        504 => edge_list(sequence, &mut fields),
        508 => loop_entity(sequence, &mut fields),
        510 => face(sequence, &mut fields),
        514 => shell(sequence, form_number, &mut fields),
        186 => solid(sequence, &mut fields),
        _ => Err(parse_error("未知 IGES 拓扑实体类型")),
    }
}

fn vertex_list(sequence: i32, fields: &mut Fields<'_>) -> Result<IgesEntity> {
    let count = fields.count("vertex count")?;
    let mut vertices = Vec::with_capacity(count);
    for _ in 0..count {
        vertices.push(XYZ::new(fields.number()?, fields.number()?, fields.number()?));
    }
    fields.finish()?;
    Ok(IgesEntity::VertexList { sequence, vertices })
}

fn edge_list(sequence: i32, fields: &mut Fields<'_>) -> Result<IgesEntity> {
    let count = fields.count("edge count")?;
    let mut edges = Vec::with_capacity(count);
    for _ in 0..count {
        edges.push(IgesEdgeEntry {
            curve: fields.integer()?,
            start_vertex_list: fields.integer()?,
            start_vertex_index: fields.index()?,
            end_vertex_list: fields.integer()?,
            end_vertex_index: fields.index()?,
        });
    }
    fields.finish()?;
    Ok(IgesEntity::EdgeList { sequence, edges })
}

fn loop_entity(sequence: i32, fields: &mut Fields<'_>) -> Result<IgesEntity> {
    let count = fields.count("loop use count")?;
    let mut uses = Vec::with_capacity(count);
    for _ in 0..count {
        let kind = fields.integer()?;
        if kind != 0 && kind != 1 { return Err(parse_error("IGES Loop use type 必须为 0 或 1")); }
        let list = fields.integer()?;
        let index = fields.index()?;
        let forward = fields.boolean()?;
        let pcurve_count = fields.count("pcurve count")?;
        let mut pcurves = Vec::with_capacity(pcurve_count);
        for _ in 0..pcurve_count {
            pcurves.push(IgesLoopPCurve {
                isoparametric: fields.boolean()?,
                curve: fields.integer()?,
            });
        }
        uses.push(IgesLoopUse { is_vertex: kind == 1, list, index, forward, pcurves });
    }
    fields.finish()?;
    Ok(IgesEntity::Loop { sequence, uses })
}

fn face(sequence: i32, fields: &mut Fields<'_>) -> Result<IgesEntity> {
    let surface = fields.integer()?;
    let count = fields.count("face loop count")?;
    let outer_loop_first = fields.boolean()?;
    let loops = (0..count).map(|_| fields.integer()).collect::<Result<Vec<_>>>()?;
    fields.finish()?;
    Ok(IgesEntity::Face { sequence, surface, outer_loop_first, loops })
}

fn shell(sequence: i32, form_number: i32, fields: &mut Fields<'_>) -> Result<IgesEntity> {
    if form_number != 1 && form_number != 2 {
        return Err(parse_error(format!("IGES Type 514 form 必须为 1 或 2: {form_number}")));
    }
    let count = fields.count("shell face count")?;
    let mut faces = Vec::with_capacity(count);
    for _ in 0..count {
        faces.push(IgesOrientedFace { face: fields.integer()?, forward: fields.boolean()? });
    }
    fields.finish()?;
    Ok(IgesEntity::Shell { sequence, closed: form_number == 1, faces })
}

fn solid(sequence: i32, fields: &mut Fields<'_>) -> Result<IgesEntity> {
    let outer_shell = IgesOrientedShell {
        shell: fields.integer()?, forward: fields.boolean()?,
    };
    let count = fields.count("void shell count")?;
    let mut void_shells = Vec::with_capacity(count);
    for _ in 0..count {
        void_shells.push(IgesOrientedShell {
            shell: fields.integer()?, forward: fields.boolean()?,
        });
    }
    fields.finish()?;
    Ok(IgesEntity::ManifoldSolidBrep { sequence, outer_shell, void_shells })
}

struct Fields<'a> { values: &'a [&'a str], cursor: usize }

impl<'a> Fields<'a> {
    fn new(values: &'a [&'a str]) -> Self { Self { values, cursor: 0 } }

    fn value(&mut self) -> Result<&'a str> {
        let value = self.values.get(self.cursor).copied()
            .ok_or_else(|| parse_error("IGES 拓扑实体参数不足"))?;
        self.cursor += 1;
        Ok(value)
    }

    fn integer(&mut self) -> Result<i32> {
        let value = self.value()?;
        value.parse().map_err(|_| parse_error(format!("IGES 整数参数无效: {value}")))
    }

    fn number(&mut self) -> Result<f32> {
        let value = self.value()?.replace(['D', 'd'], "E");
        value.parse().map_err(|_| parse_error(format!("IGES 浮点参数无效: {value}")))
    }

    fn boolean(&mut self) -> Result<bool> {
        match self.integer()? { 0 => Ok(false), 1 => Ok(true), _ => Err(parse_error("IGES 布尔参数必须为 0 或 1")) }
    }

    fn count(&mut self, label: &str) -> Result<usize> {
        let value = self.integer()?;
        if !(0..=1_000_000).contains(&value) {
            return Err(parse_error(format!("IGES {label} 超出范围: {value}")));
        }
        Ok(value as usize)
    }

    fn index(&mut self) -> Result<usize> {
        let value = self.integer()?;
        if value <= 0 { return Err(parse_error("IGES 列表索引必须从 1 开始")); }
        Ok(value as usize)
    }

    fn finish(&self) -> Result<()> {
        if self.cursor == self.values.len() { Ok(()) }
        else { Err(parse_error("IGES 拓扑实体包含多余参数")) }
    }
}

fn parse_error(message: impl Into<String>) -> RcmgError {
    RcmgError::ParseError(message.into())
}
