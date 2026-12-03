//! 基于面板-折弯有向图的确定性钣金展开。

extern crate alloc;

mod cutout;

pub use cutout::{FlattenedCutout, SheetMetalCutout};

use alloc::{
    collections::{BTreeMap, VecDeque},
    string::String,
    vec::Vec,
};
use core::fmt;

use rcmg_core::XYZ;

const TOLERANCE: f32 = 1.0e-6;

/// 一张由切线边界围成的刚性钣金面板。
#[derive(Debug, Clone, PartialEq)]
pub struct SheetMetalPanel {
    #[doc = "面板的稳定标识。"]
    pub id: String,
    /// 可包含外环及孔环；每个环不重复首点。
    pub loops: Vec<Vec<XYZ<f32>>>,
}

/// 父面板到子面板的一条有向折弯。
#[derive(Debug, Clone, PartialEq)]
pub struct SheetMetalBendConnection {
    #[doc = "折弯连接的稳定标识。"]
    pub id: String,
    #[doc = "保持当前展开姿态的父面板标识。"]
    pub parent_panel: String,
    #[doc = "绕折弯轴展开的子面板标识。"]
    pub child_panel: String,
    #[doc = "成形状态下折弯轴的起点。"]
    pub axis_start: XYZ<f32>,
    #[doc = "成形状态下折弯轴的终点。"]
    pub axis_end: XYZ<f32>,
    /// 父面板一侧的切线起点。
    pub parent_tangent_start: XYZ<f32>,
    /// 父面板一侧的切线终点。
    pub parent_tangent_end: XYZ<f32>,
    /// 从展开状态到成形状态的有符号角。
    pub fold_angle_radians: f32,
    /// 父面板展开平面内从折弯轴指向子面板的方向。
    pub flat_direction: XYZ<f32>,
    #[doc = "平整图中折弯带的中性层展开长度。"]
    pub bend_allowance: f32,
    #[doc = "成形状态下的内侧折弯半径。"]
    pub inside_radius: f32,
}

/// 展开基准平面。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlatPatternFrame {
    #[doc = "平整图二维坐标系的三维原点。"]
    pub origin: XYZ<f32>,
    #[doc = "平整图横向单位轴。"]
    pub u_axis: XYZ<f32>,
    #[doc = "平整图纵向单位轴。"]
    pub v_axis: XYZ<f32>,
}

/// 一张完成展开和二维投影的面板。
#[derive(Debug, Clone, PartialEq)]
pub struct FlattenedPanel {
    #[doc = "源面板的稳定标识。"]
    pub id: String,
    #[doc = "投影到平整图坐标系的闭合边界环。"]
    pub loops: Vec<Vec<[f32; 2]>>,
}

/// 一条展开折弯线及其中性层带宽。
#[derive(Debug, Clone, PartialEq)]
pub struct FlattenedBend {
    #[doc = "源折弯连接的稳定标识。"]
    pub id: String,
    #[doc = "固定侧父面板的稳定标识。"]
    pub parent_panel: String,
    #[doc = "移动侧子面板的稳定标识。"]
    pub child_panel: String,
    #[doc = "平整图中折弯中心线的起点。"]
    pub line_start: [f32; 2],
    #[doc = "平整图中折弯中心线的终点。"]
    pub line_end: [f32; 2],
    #[doc = "平整图中由父面板指向子面板的方向。"]
    pub flat_direction: [f32; 2],
    #[doc = "折弯带的中性层展开长度。"]
    pub bend_allowance: f32,
    #[doc = "成形状态下的内侧折弯半径。"]
    pub inside_radius: f32,
    #[doc = "从平整状态到成形状态的有符号折叠角。"]
    pub fold_angle_radians: f32,
}

/// 完整钣金展开结果。
#[derive(Debug, Clone, PartialEq)]
pub struct SheetMetalFlatPattern {
    #[doc = "展开树根面板的稳定标识。"]
    pub root_panel: String,
    #[doc = "展开后的全部面板。"]
    pub panels: Vec<FlattenedPanel>,
    #[doc = "展开后的全部折弯记录。"]
    pub bends: Vec<FlattenedBend>,
    #[doc = "随参考面板一起展开的裁切轮廓。"]
    pub cutouts: Vec<FlattenedCutout>,
    #[doc = "平整图轴对齐包围盒的最小坐标。"]
    pub minimum: [f32; 2],
    #[doc = "平整图轴对齐包围盒的最大坐标。"]
    pub maximum: [f32; 2],
}

/// 面板图展开错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetMetalUnfoldError {
    #[doc = "平整图坐标系退化或轴不正交。"]
    InvalidFrame,
    #[doc = "没有可展开的面板。"]
    EmptyPanels,
    #[doc = "存在重复的面板标识。"]
    DuplicatePanel,
    #[doc = "存在重复的折弯标识。"]
    DuplicateBend,
    #[doc = "存在重复的裁切标识。"]
    DuplicateCutout,
    #[doc = "指定的根面板不存在。"]
    MissingRoot,
    #[doc = "面板标识或边界无效。"]
    InvalidPanel,
    #[doc = "折弯引用、轴线或制造参数无效。"]
    InvalidBend,
    #[doc = "裁切引用、标识或边界无效。"]
    InvalidCutout,
    #[doc = "同一子面板由多个父折弯连接。"]
    MultipleParents,
    #[doc = "面板关系包含环路或存在未连接分量。"]
    CycleOrDisconnected,
}

impl fmt::Display for SheetMetalUnfoldError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidFrame => "展开基准平面退化",
            Self::EmptyPanels => "展开至少需要一张面板",
            Self::DuplicatePanel => "展开面板 ID 重复",
            Self::DuplicateBend => "展开折弯 ID 重复",
            Self::DuplicateCutout => "展开制造切割 ID 重复",
            Self::MissingRoot => "展开根面板不存在",
            Self::InvalidPanel => "展开面板边界无效",
            Self::InvalidBend => "展开折弯参数或引用无效",
            Self::InvalidCutout => "展开制造切割轮廓无效",
            Self::MultipleParents => "一张子面板不能由多条父折弯驱动",
            Self::CycleOrDisconnected => "折弯图包含环或存在无法从根面板到达的面板",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for SheetMetalUnfoldError {}

/// 将一棵有向面板-折弯树展开到统一二维基准平面。
pub fn unfold_sheet_metal(
    panels: &[SheetMetalPanel],
    bends: &[SheetMetalBendConnection],
    root_panel: &str,
    frame: FlatPatternFrame,
) -> Result<SheetMetalFlatPattern, SheetMetalUnfoldError> {
    unfold_sheet_metal_with_cutouts(panels, bends, &[], root_panel, frame)
}

/// 将面板、折弯和绑定面板的制造切割轮廓展开到统一二维基准平面。
pub fn unfold_sheet_metal_with_cutouts(
    panels: &[SheetMetalPanel],
    bends: &[SheetMetalBendConnection],
    cutouts: &[SheetMetalCutout],
    root_panel: &str,
    frame: FlatPatternFrame,
) -> Result<SheetMetalFlatPattern, SheetMetalUnfoldError> {
    let u = unit(frame.u_axis).ok_or(SheetMetalUnfoldError::InvalidFrame)?;
    let mut v = frame.v_axis - u * frame.v_axis.dot(u);
    v = unit(v).ok_or(SheetMetalUnfoldError::InvalidFrame)?;
    let normal = unit(u.cross(v)).ok_or(SheetMetalUnfoldError::InvalidFrame)?;
    if panels.is_empty() {
        return Err(SheetMetalUnfoldError::EmptyPanels);
    }
    let panel_map = unique_panels(panels)?;
    if !panel_map.contains_key(root_panel) {
        return Err(SheetMetalUnfoldError::MissingRoot);
    }
    validate_bends(bends, &panel_map)?;
    cutout::validate(cutouts, &panel_map)?;

    let mut transforms = BTreeMap::<String, RigidMap>::new();
    transforms.insert(root_panel.into(), RigidMap::identity());
    let mut queue = VecDeque::from([root_panel.to_string()]);
    let mut flat_bends = Vec::with_capacity(bends.len());
    while let Some(parent) = queue.pop_front() {
        let parent_map = transforms[&parent];
        for bend in bends.iter().filter(|item| item.parent_panel == parent) {
            if transforms.contains_key(&bend.child_panel) {
                return Err(SheetMetalUnfoldError::CycleOrDisconnected);
            }
            let axis_start = parent_map.point(bend.axis_start);
            let axis_end = parent_map.point(bend.axis_end);
            let tangent_start = parent_map.point(bend.parent_tangent_start);
            let tangent_end = parent_map.point(bend.parent_tangent_end);
            let axis = unit(axis_end - axis_start).ok_or(SheetMetalUnfoldError::InvalidBend)?;
            let direction = unit(parent_map.vector(bend.flat_direction))
                .ok_or(SheetMetalUnfoldError::InvalidBend)?;
            if direction.dot(normal).abs() > 1.0e-4 || direction.dot(axis).abs() > 1.0e-4 {
                return Err(SheetMetalUnfoldError::InvalidBend);
            }
            let child_map = parent_map
                .rotated_about(axis_start, axis, -bend.fold_angle_radians)
                .translated(direction * bend.bend_allowance);
            transforms.insert(bend.child_panel.clone(), child_map);
            queue.push_back(bend.child_panel.clone());
            flat_bends.push(FlattenedBend {
                id: bend.id.clone(),
                parent_panel: bend.parent_panel.clone(),
                child_panel: bend.child_panel.clone(),
                line_start: project(
                    tangent_start + direction * (bend.bend_allowance * 0.5),
                    frame.origin,
                    u,
                    v,
                ),
                line_end: project(
                    tangent_end + direction * (bend.bend_allowance * 0.5),
                    frame.origin,
                    u,
                    v,
                ),
                flat_direction: [direction.dot(u), direction.dot(v)],
                bend_allowance: bend.bend_allowance,
                inside_radius: bend.inside_radius,
                fold_angle_radians: bend.fold_angle_radians,
            });
        }
    }
    if transforms.len() != panels.len() {
        return Err(SheetMetalUnfoldError::CycleOrDisconnected);
    }
    let flattened = panels
        .iter()
        .map(|panel| {
            let transform = transforms[&panel.id];
            FlattenedPanel {
                id: panel.id.clone(),
                loops: panel
                    .loops
                    .iter()
                    .map(|loop_item| {
                        loop_item
                            .iter()
                            .map(|point| project(transform.point(*point), frame.origin, u, v))
                            .collect()
                    })
                    .collect(),
            }
        })
        .collect::<Vec<_>>();
    let flattened_cutouts = cutouts
        .iter()
        .map(|cutout| {
            let transform = transforms[&cutout.reference_panel];
            FlattenedCutout {
                id: cutout.id.clone(),
                reference_panel: cutout.reference_panel.clone(),
                boundary: cutout
                    .boundary
                    .iter()
                    .map(|point| project(transform.point(*point), frame.origin, u, v))
                    .collect(),
            }
        })
        .collect::<Vec<_>>();
    let (minimum, maximum) = bounds(&flattened, &flat_bends, &flattened_cutouts);
    Ok(SheetMetalFlatPattern {
        root_panel: root_panel.into(),
        panels: flattened,
        bends: flat_bends,
        cutouts: flattened_cutouts,
        minimum,
        maximum,
    })
}

fn unique_panels(
    panels: &[SheetMetalPanel],
) -> Result<BTreeMap<&str, &SheetMetalPanel>, SheetMetalUnfoldError> {
    let mut map = BTreeMap::new();
    for panel in panels {
        if panel.id.is_empty()
            || panel.loops.is_empty()
            || panel.loops.iter().any(|loop_item| loop_item.len() < 3)
        {
            return Err(SheetMetalUnfoldError::InvalidPanel);
        }
        if map.insert(panel.id.as_str(), panel).is_some() {
            return Err(SheetMetalUnfoldError::DuplicatePanel);
        }
    }
    Ok(map)
}

fn validate_bends(
    bends: &[SheetMetalBendConnection],
    panels: &BTreeMap<&str, &SheetMetalPanel>,
) -> Result<(), SheetMetalUnfoldError> {
    let mut ids = BTreeMap::new();
    let mut children = BTreeMap::new();
    for bend in bends {
        if bend.id.is_empty() || ids.insert(bend.id.as_str(), ()).is_some() {
            return Err(SheetMetalUnfoldError::DuplicateBend);
        }
        if !panels.contains_key(bend.parent_panel.as_str())
            || !panels.contains_key(bend.child_panel.as_str())
            || bend.parent_panel == bend.child_panel
            || !bend.fold_angle_radians.is_finite()
            || bend.fold_angle_radians.abs() <= TOLERANCE
            || !bend.bend_allowance.is_finite()
            || bend.bend_allowance < 0.0
            || !bend.inside_radius.is_finite()
            || bend.inside_radius < 0.0
            || (bend.axis_end - bend.axis_start).length() <= TOLERANCE
            || (bend.parent_tangent_end - bend.parent_tangent_start).length() <= TOLERANCE
        {
            return Err(SheetMetalUnfoldError::InvalidBend);
        }
        if children.insert(bend.child_panel.as_str(), ()).is_some() {
            return Err(SheetMetalUnfoldError::MultipleParents);
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
struct RigidMap {
    rotation: [[f32; 3]; 3],
    translation: XYZ<f32>,
}

impl RigidMap {
    const fn identity() -> Self {
        Self {
            rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            translation: XYZ::new(0.0, 0.0, 0.0),
        }
    }
    fn point(self, value: XYZ<f32>) -> XYZ<f32> {
        self.vector(value) + self.translation
    }
    fn vector(self, value: XYZ<f32>) -> XYZ<f32> {
        XYZ::new(
            self.rotation[0][0] * value.x
                + self.rotation[0][1] * value.y
                + self.rotation[0][2] * value.z,
            self.rotation[1][0] * value.x
                + self.rotation[1][1] * value.y
                + self.rotation[1][2] * value.z,
            self.rotation[2][0] * value.x
                + self.rotation[2][1] * value.y
                + self.rotation[2][2] * value.z,
        )
    }
    fn rotated_about(self, origin: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> Self {
        let rotation = axis_rotation(axis, angle);
        Self {
            rotation: multiply(rotation, self.rotation),
            translation: apply_matrix(rotation, self.translation - origin) + origin,
        }
    }
    fn translated(mut self, value: XYZ<f32>) -> Self {
        self.translation += value;
        self
    }
}

fn axis_rotation(axis: XYZ<f32>, angle: f32) -> [[f32; 3]; 3] {
    let c = angle.cos();
    let s = angle.sin();
    let d = 1.0 - c;
    let x = axis.x;
    let y = axis.y;
    let z = axis.z;
    [
        [c + x * x * d, x * y * d - z * s, x * z * d + y * s],
        [y * x * d + z * s, c + y * y * d, y * z * d - x * s],
        [z * x * d - y * s, z * y * d + x * s, c + z * z * d],
    ]
}
fn multiply(a: [[f32; 3]; 3], b: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    r
}
fn apply_matrix(m: [[f32; 3]; 3], v: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        m[0][0] * v.x + m[0][1] * v.y + m[0][2] * v.z,
        m[1][0] * v.x + m[1][1] * v.y + m[1][2] * v.z,
        m[2][0] * v.x + m[2][1] * v.y + m[2][2] * v.z,
    )
}
fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length.is_finite() && length > TOLERANCE).then(|| value / length)
}
fn project(point: XYZ<f32>, origin: XYZ<f32>, u: XYZ<f32>, v: XYZ<f32>) -> [f32; 2] {
    let d = point - origin;
    [d.dot(u), d.dot(v)]
}
fn bounds(
    panels: &[FlattenedPanel],
    bends: &[FlattenedBend],
    cutouts: &[FlattenedCutout],
) -> ([f32; 2], [f32; 2]) {
    let mut min = [f32::INFINITY; 2];
    let mut max = [f32::NEG_INFINITY; 2];
    for point in panels
        .iter()
        .flat_map(|p| p.loops.iter())
        .flatten()
        .chain(bends.iter().flat_map(|b| [&b.line_start, &b.line_end]))
        .chain(cutouts.iter().flat_map(|c| c.boundary.iter()))
    {
        min[0] = min[0].min(point[0]);
        min[1] = min[1].min(point[1]);
        max[0] = max[0].max(point[0]);
        max[1] = max[1].max(point[1]);
    }
    (min, max)
}
