//! 任意轴专业孔特征的封闭旋转刀具体生成。

extern crate alloc;

use alloc::{format,string::ToString,vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology,CurveGeometry};

use crate::{ExactProfileEdge,ExactProfileLoop,ExactProfileRegion,append_brep,revolve_exact_regions};

/// 孔口几何类型。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HoleCutterKind {
    /// 等直径孔。
    Simple,
    /// 圆柱沉孔。
    Counterbore {
        /// 沉孔直径。
        diameter: f32,
        /// 沉孔深度。
        depth: f32,
    },
    /// 圆锥沉头孔，`angle_degrees` 为包含角。
    Countersink {
        /// 沉头口直径。
        diameter: f32,
        /// 圆锥包含角，单位为度。
        angle_degrees: f32,
    },
}

/// 孔刀具体参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoleCutterParams {
    /// 刀具体起始中心。
    pub origin: XYZ<f32>,
    /// 从孔口指向实体内部的轴向。
    pub direction: XYZ<f32>,
    /// 主孔直径。
    pub diameter: f32,
    /// 圆柱段深度。
    pub depth: f32,
    /// 盲孔钻尖包含角。
    pub tip_angle_degrees: f32,
    /// 环向离散段数。
    pub segments: usize,
    /// 孔口类型。
    pub kind: HoleCutterKind,
    /// 是否使用平底，通孔应设为 `true`。
    pub flat_end: bool,
}

/// 封闭孔刀具体。
#[derive(Debug, Clone, PartialEq)]
pub struct HoleCutter {
    /// 刀具体顶点。
    pub vertices: Vec<XYZ<f32>>,
    /// 外向定向三角形。
    pub faces: Vec<[usize; 3]>,
}

/// 生成简单孔、沉孔或沉头孔的封闭旋转刀具体。
pub fn build_hole_cutter(params: &HoleCutterParams) -> Result<HoleCutter, &'static str> {
    validate(params)?;
    let direction = unit(params.direction).ok_or("孔方向不能为零")?;
    let reference = if direction.x.abs() < 0.8 { XYZ::new(1.0, 0.0, 0.0) } else { XYZ::new(0.0, 1.0, 0.0) };
    let axis_u = unit(cross(reference, direction)).ok_or("无法构造孔截面坐标系")?;
    let axis_v = cross(direction, axis_u);
    let radius = params.diameter * 0.5;
    let mut profile = Vec::<(f32, f32)>::new();
    match params.kind {
        HoleCutterKind::Simple => profile.push((0.0, radius)),
        HoleCutterKind::Counterbore { diameter, depth } => {
            profile.extend([(0.0, diameter * 0.5), (depth, diameter * 0.5), (depth, radius)]);
        }
        HoleCutterKind::Countersink { diameter, angle_degrees } => {
            let sink_depth = (diameter * 0.5 - radius) / (angle_degrees.to_radians() * 0.5).tan();
            if sink_depth >= params.depth { return Err("沉头深度不能达到或超过孔深"); }
            profile.extend([(0.0, diameter * 0.5), (sink_depth, radius)]);
        }
    }
    profile.push((params.depth, radius));
    let mut vertices = Vec::new();
    for (depth, ring_radius) in &profile {
        for segment in 0..params.segments {
            let angle = core::f32::consts::TAU * segment as f32 / params.segments as f32;
            vertices.push(params.origin + direction * *depth + axis_u * (ring_radius * angle.cos()) + axis_v * (ring_radius * angle.sin()));
        }
    }
    let mut faces = Vec::new();
    for ring in 0..profile.len() - 1 {
        for segment in 0..params.segments { let next = (segment + 1) % params.segments;
            let a = ring * params.segments + segment; let b = (ring + 1) * params.segments + segment;
            let an = ring * params.segments + next; let bn = (ring + 1) * params.segments + next;
            faces.extend([[a, bn, b], [a, an, bn]]);
        }
    }
    let start_center = vertices.len(); vertices.push(params.origin);
    for segment in 0..params.segments { let next = (segment + 1) % params.segments; faces.push([start_center, next, segment]); }
    let last_ring = (profile.len() - 1) * params.segments;
    let end_center = vertices.len();
    let end = if params.flat_end { params.origin + direction * params.depth } else {
        let tip_depth = radius / (params.tip_angle_degrees.to_radians() * 0.5).tan(); params.origin + direction * (params.depth + tip_depth)
    };
    vertices.push(end);
    for segment in 0..params.segments { let next = (segment + 1) % params.segments; faces.push([end_center, last_ring + segment, last_ring + next]); }
    Ok(HoleCutter { vertices, faces })
}

/// 由一个或多个解析凸旋转体组成的精确孔刀。
#[derive(Debug,Clone)]
pub struct ExactHoleCutter {
    /// 合并保存各独立凸体的 B-Rep 拓扑。
    pub topology:BRepTopology,
    /// 按布尔执行顺序保存的独立凸刀具体。
    pub bodies:Vec<BRepTopology>,
    /// 可由精确凸布尔逐一处理的体块数量。
    pub body_count:usize,
}

/// 生成不依赖环向离散段数的解析凸体孔刀集合。
pub fn build_exact_hole_cutter(
    params:&HoleCutterParams,
    tolerance:f32,
)->Result<ExactHoleCutter,&'static str>{
    validate_geometry(params)?;
    if !tolerance.is_finite()||tolerance<=0.0{return Err("精确孔刀容差必须是有限正数");}
    let direction=unit(params.direction).ok_or("孔方向不能为零")?;
    let reference=if direction.x.abs()<0.8{XYZ::new(1.0,0.0,0.0)}else{XYZ::new(0.0,1.0,0.0)};
    let radial=unit(cross(reference,direction)).ok_or("无法构造精确孔刀截面坐标系")?;
    let radius=params.diameter*0.5;
    let mut profiles=vec![("hole_shaft",vec![(0.0,0.0),(params.depth,0.0),(params.depth,radius),(0.0,radius)])];
    if !params.flat_end&&params.tip_angle_degrees<179.999{
        let tip=params.depth+radius/(params.tip_angle_degrees.to_radians()*0.5).tan();
        profiles.push(("hole_drill_tip",vec![(params.depth,0.0),(tip,0.0),(params.depth,radius)]));
    }
    match params.kind{
        HoleCutterKind::Simple=>{}
        HoleCutterKind::Counterbore{diameter,depth}=>{let outer=diameter*0.5;profiles.push(("hole_counterbore",vec![(0.0,0.0),(depth,0.0),(depth,outer),(0.0,outer)]));}
        HoleCutterKind::Countersink{diameter,angle_degrees}=>{let outer=diameter*0.5;let sink_depth=(outer-radius)/(angle_degrees.to_radians()*0.5).tan();if sink_depth>=params.depth{return Err("沉头深度不能达到或超过孔深");}profiles.push(("hole_countersink",vec![(0.0,0.0),(sink_depth,0.0),(sink_depth,radius),(0.0,outer)]));}
    }
    let mut topology=BRepTopology::new();
    let mut bodies=Vec::with_capacity(profiles.len());
    for(name,profile)in &profiles{let result=revolve_profile(params.origin,direction,radial,name,profile,tolerance)?;append_brep(&mut topology,&result.topology);bodies.push(result.topology);}
    topology.validate().map_err(|_|"精确孔刀集合拓扑引用无效")?;
    Ok(ExactHoleCutter{topology,body_count:bodies.len(),bodies})
}

fn revolve_profile(origin:XYZ<f32>,direction:XYZ<f32>,radial:XYZ<f32>,name:&str,profile:&[(f32,f32)],tolerance:f32)->Result<crate::ExactRevolveResult,&'static str>{
    let points=profile.iter().map(|(depth,radius)|origin+direction**depth+radial**radius).collect::<Vec<_>>();
    let edges=(0..points.len()).map(|index|{let next=(index+1)%points.len();ExactProfileEdge{source_name:format!("{name}_edge_{index}"),start:points[index],end:points[next],curve:CurveGeometry::Line{start:points[index],end:points[next]},parameter_range:(0.0,1.0)}}).collect();
    let region=ExactProfileRegion{source_name:name.to_string(),outer:ExactProfileLoop{source_name:format!("{name}_outer"),edges},holes:Vec::new()};
    let mut result=revolve_exact_regions(&[region],origin,direction,radial,origin,direction,core::f32::consts::TAU,tolerance)?;
    crate::exact_revolved_line_canonicalization::canonicalize_revolved_line_surfaces(&mut result.topology,tolerance)?;
    // 孔刀与通用旋转基本体必须经过同一拓扑规范化边界；否则轴上退化边和
    // 旋转缝会在布尔交线物化时被当作开放边，且结果会依赖刀具轴向。
    rcmg_topo::compact_exact_solid_brep(&mut result.topology)
        .map_err(|_| "精确孔刀旋转拓扑压实失败")?;
    Ok(result)
}

fn validate(params: &HoleCutterParams) -> Result<(), &'static str> {
    validate_geometry(params)?;
    if !(12..=512).contains(&params.segments){return Err("孔环向段数无效");}
    Ok(())
}
fn validate_geometry(params:&HoleCutterParams)->Result<(),&'static str>{
    if !params.diameter.is_finite() || !params.depth.is_finite() || params.diameter <= 0.0 || params.depth <= 0.0 || ![params.origin.x,params.origin.y,params.origin.z,params.direction.x,params.direction.y,params.direction.z].into_iter().all(f32::is_finite) { return Err("孔位置、方向、直径或深度无效"); }
    if !params.flat_end && (!params.tip_angle_degrees.is_finite() || !(60.0..=180.0).contains(&params.tip_angle_degrees)) { return Err("钻尖角必须位于 60..=180 度"); }
    match params.kind {
        HoleCutterKind::Simple => Ok(()),
        HoleCutterKind::Counterbore { diameter, depth } if diameter > params.diameter && depth > 0.0 && depth < params.depth && diameter.is_finite() && depth.is_finite() => Ok(()),
        HoleCutterKind::Countersink { diameter, angle_degrees } if diameter > params.diameter && diameter.is_finite() && angle_degrees.is_finite() && (30.0..=150.0).contains(&angle_degrees) => Ok(()),
        _ => Err("沉孔或沉头参数无效"),
    }
}
fn dot(left: XYZ<f32>, right: XYZ<f32>) -> f32 { left.x * right.x + left.y * right.y + left.z * right.z }
fn cross(left: XYZ<f32>, right: XYZ<f32>) -> XYZ<f32> { XYZ::new(left.y * right.z - left.z * right.y, left.z * right.x - left.x * right.z, left.x * right.y - left.y * right.x) }
fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> { let length = dot(value, value).sqrt(); (length > 1.0e-8).then(|| value * (1.0 / length)) }
