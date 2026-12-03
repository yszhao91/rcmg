//! 基础解析图元约束的可微残差映射。

mod curve;
mod curve_constraints;
mod geometry;

use alloc::vec::Vec;
use rcmg_calculus::DifferentiableScalar;

use geometry::{EntityState, Vector3, branch_angle, distance, normalize, point_line_distance, reflect};
use crate::constraints::types::{Constraint, ConstraintAxis, GeometricEntity, TangentMode};
use super::ConstraintError;

pub(super) fn supports_all(constraints: &[Constraint]) -> bool {
    let _ = constraints;
    true
}

pub(super) fn all<S: DifferentiableScalar>(constraints: &[Constraint], entities: &[GeometricEntity], state: &[S]) -> Result<Vec<S>, ConstraintError> {
    let view = EntityState::new(entities, state)?;
    let mut result = Vec::new();
    for constraint in constraints { result.extend(one(constraint, &view)?); }
    Ok(result)
}

fn one<S: DifferentiableScalar>(constraint: &Constraint, view: &EntityState<'_, S>) -> Result<Vec<S>, ConstraintError> {
    let scalar = |value: S| alloc::vec![value];
    let constant = |value: f32| S::constant(f64::from(value));
    Ok(match constraint {
        Constraint::Distance{entity_a,entity_b,distance:target} => scalar(distance(view.point(*entity_a)?,view.point(*entity_b)?)-constant(*target)),
        Constraint::DistanceX{entity_a,entity_b,distance:target} => scalar(view.point(*entity_b)?.x-view.point(*entity_a)?.x-constant(*target)),
        Constraint::DistanceY{entity_a,entity_b,distance:target} => scalar(view.point(*entity_b)?.y-view.point(*entity_a)?.y-constant(*target)),
        Constraint::DistanceZ{entity_a,entity_b,distance:target} => scalar(view.point(*entity_b)?.z-view.point(*entity_a)?.z-constant(*target)),
        Constraint::PointLineDistancePoints{point,start,end,distance:target,side,plane_normal} => scalar(side_distance(view.point(*point)?,view.point(*start)?,view.point(*end)?,*side,*plane_normal)-constant(*target)),
        Constraint::ParallelDistancePoints{a0,a1,b0,b1,distance:target,side,plane_normal} => {
            let first=normalize(view.point(*a1)?.sub(view.point(*a0)?)); let second=normalize(view.point(*b1)?.sub(view.point(*b0)?));
            let mut values=first.cross(&second).values(); values.push(side_distance(view.point(*b0)?,view.point(*a0)?,view.point(*a1)?,*side,*plane_normal)-constant(*target)); values
        }
        Constraint::Angle{line_a,line_b,angle,branch,plane_normal} => { let(a0,a1)=view.line(*line_a)?;let(b0,b1)=view.line(*line_b)?;scalar(branch_angle(a1.sub(a0),b1.sub(b0),Vector3::constant(f64::from(plane_normal.x),f64::from(plane_normal.y),f64::from(plane_normal.z)),*branch)-constant(*angle)) }
        Constraint::Parallel{line_a,line_b} => { let(a0,a1)=view.line(*line_a)?;let(b0,b1)=view.line(*line_b)?;normalize(a1.sub(a0)).cross(&normalize(b1.sub(b0))).values() }
        Constraint::Perpendicular{line_a,line_b} => { let(a0,a1)=view.line(*line_a)?;let(b0,b1)=view.line(*line_b)?;scalar(normalize(a1.sub(a0)).dot(&normalize(b1.sub(b0)))) }
        Constraint::Coincident{point_a,point_b} => view.point(*point_a)?.sub(view.point(*point_b)?).values(),
        Constraint::Tangent{curve_a,curve_b,point} => tangent(view,*curve_a,*curve_b,*point)?,
        Constraint::CircleTangent{circle_a,circle_b,mode} => { let(a,ra)=view.circle(*circle_a)?;let(b,rb)=view.circle(*circle_b)?;let target=match mode{TangentMode::External=>ra+rb,TangentMode::Internal=>(ra-rb).abs()};scalar(distance(a,b)-target) }
        Constraint::Horizontal{line} => {let(start,end)=view.line(*line)?;scalar(end.y-start.y)}
        Constraint::Vertical{line} => {let(start,end)=view.line(*line)?;scalar(end.x-start.x)}
        Constraint::HorizontalPoints{point_a,point_b} => scalar(view.point(*point_a)?.y-view.point(*point_b)?.y),
        Constraint::VerticalPoints{point_a,point_b} => scalar(view.point(*point_a)?.x-view.point(*point_b)?.x),
        Constraint::Collinear{point_a,point_b,point_c} => view.point(*point_b)?.sub(view.point(*point_a)?).cross(&view.point(*point_c)?.sub(view.point(*point_a)?)).values(),
        Constraint::Symmetric{entity_a,entity_b,axis} => {let(start,end)=view.line(*axis)?;reflect(view.point(*entity_a)?,start,end).sub(view.point(*entity_b)?).values()}
        Constraint::EqualLength{line_a,line_b} => {let(a0,a1)=view.line(*line_a)?;let(b0,b1)=view.line(*line_b)?;scalar(distance(a0,a1)-distance(b0,b1))}
        Constraint::EqualRadius{circle_a,circle_b} => scalar(view.circle(*circle_a)?.1-view.circle(*circle_b)?.1),
        Constraint::EqualDistance{entity_a,entity_b,entity_c,entity_d} => scalar(distance(view.point(*entity_a)?,view.point(*entity_b)?)-distance(view.point(*entity_c)?,view.point(*entity_d)?)),
        Constraint::Radius{circle,radius} => scalar(view.circle(*circle)?.1-constant(*radius)),
        Constraint::Diameter{circle,diameter} => scalar(view.circle(*circle)?.1*S::constant(2.0)-constant(*diameter)),
        Constraint::ArcLength{arc,length} => {let(radius,start,end)=view.arc(*arc)?;scalar(radius*(end-start).abs()-constant(*length))}
        Constraint::LockCoordinate{entity,axis,value} => {let point=view.point(*entity)?;let coordinate=match axis{ConstraintAxis::X=>point.x,ConstraintAxis::Y=>point.y,ConstraintAxis::Z=>point.z};scalar(coordinate-constant(*value))}
        Constraint::Fixed{..} => Vec::new(),
        Constraint::PointOnLine{point,line} => {let(start,end)=view.line(*line)?;view.point(*point)?.sub(start.clone()).cross(&normalize(end.sub(start))).values()}
        Constraint::PointOnCircle{point,circle} => {let(center,radius)=view.circle(*circle)?;scalar(distance(view.point(*point)?,center)-radius)}
        Constraint::Midpoint{point,line} => {let(start,end)=view.line(*line)?;view.point(*point)?.sub(start.add(end).scale(S::constant(0.5))).values()}
        Constraint::Concentric{circle_a,circle_b} => view.circle(*circle_a)?.0.sub(view.circle(*circle_b)?.0).values(),
        Constraint::AnglePoints{a0,a1,b0,b1,angle,branch,plane_normal} => scalar(branch_angle(view.point(*a1)?.sub(view.point(*a0)?),view.point(*b1)?.sub(view.point(*b0)?),Vector3::constant(f64::from(plane_normal.x),f64::from(plane_normal.y),f64::from(plane_normal.z)),*branch)-constant(*angle)),
        Constraint::ParallelPoints{a0,a1,b0,b1} => normalize(view.point(*a1)?.sub(view.point(*a0)?)).cross(&normalize(view.point(*b1)?.sub(view.point(*b0)?))).values(),
        Constraint::PerpendicularPoints{a0,a1,b0,b1} => scalar(normalize(view.point(*a1)?.sub(view.point(*a0)?)).dot(&normalize(view.point(*b1)?.sub(view.point(*b0)?)))),
        Constraint::PointOnLinePoints{point,start,end} => view.point(*point)?.sub(view.point(*start)?).cross(&normalize(view.point(*end)?.sub(view.point(*start)?))).values(),
        Constraint::PointOnRayPoints{point,origin,through} => {let offset=view.point(*point)?.sub(view.point(*origin)?);let direction=normalize(view.point(*through)?.sub(view.point(*origin)?));let mut values=offset.cross(&direction).values();let behind=-offset.dot(&direction);values.push(if behind.value()>0.0{behind}else{S::constant(0.0)});values}
        Constraint::PointOnCirclePoints{point,center,rim} => scalar(distance(view.point(*point)?,view.point(*center)?)-distance(view.point(*rim)?,view.point(*center)?)),
        Constraint::MidpointPoints{point,start,end} => view.point(*point)?.sub(view.point(*start)?.add(view.point(*end)?).scale(S::constant(0.5))).values(),
        Constraint::SymmetricPoints{a,b,axis_start,axis_end} => reflect(view.point(*a)?,view.point(*axis_start)?,view.point(*axis_end)?).sub(view.point(*b)?).values(),
        Constraint::PlanarSymmetricPoints{a,b,axis_start,axis_end,plane_normal} => {
            let origin=view.point(*axis_start)?;
            let direction=normalize(view.point(*axis_end)?.sub(origin.clone()));
            let normal=Vector3::constant(f64::from(plane_normal.x),f64::from(plane_normal.y),f64::from(plane_normal.z));
            let lateral=normalize(normal.cross(&direction));
            let offset_a=view.point(*a)?.sub(origin.clone());
            let offset_b=view.point(*b)?.sub(origin);
            alloc::vec![offset_a.dot(&direction)-offset_b.dot(&direction),offset_a.dot(&lateral)+offset_b.dot(&lateral)]
        }
        Constraint::TangentLineCirclePoints{line_start,line_end,center,rim,plane_normal,side} => {let start=view.point(*line_start)?;let direction=normalize(view.point(*line_end)?.sub(start.clone()));let normal=Vector3::constant(f64::from(plane_normal.x),f64::from(plane_normal.y),f64::from(plane_normal.z));let lateral=normalize(normal.cross(&direction));let signed=view.point(*center)?.sub(start).dot(&lateral);scalar(signed-S::constant(f64::from(side.signum()))*distance(view.point(*center)?,view.point(*rim)?))}
        Constraint::TangentCirclesPoints{center_a,rim_a,center_b,rim_b,mode} => {let ca=view.point(*center_a)?;let cb=view.point(*center_b)?;let ra=distance(ca.clone(),view.point(*rim_a)?);let rb=distance(cb.clone(),view.point(*rim_b)?);let target=match mode{TangentMode::External=>ra+rb,TangentMode::Internal=>(ra-rb).abs()};scalar(distance(ca,cb)-target)}
        Constraint::ArcLengthPoints{center,start,end,length,branch,plane_normal} => {let center=view.point(*center)?;let start=view.point(*start)?;let end=view.point(*end)?;let normal=Vector3::constant(f64::from(plane_normal.x),f64::from(plane_normal.y),f64::from(plane_normal.z));scalar(distance(center.clone(),start.clone())*branch_angle(start.sub(center.clone()),end.sub(center),normal,*branch)-constant(*length))}
        Constraint::ArcSweepAnglePoints{center,start,end,angle,branch,plane_normal} => {let center=view.point(*center)?;let start=view.point(*start)?;let end=view.point(*end)?;let normal=Vector3::constant(f64::from(plane_normal.x),f64::from(plane_normal.y),f64::from(plane_normal.z));scalar(branch_angle(start.sub(center.clone()),end.sub(center),normal,*branch)-constant(*angle))}
        Constraint::PointOnCurve{..}|Constraint::PointCurveDistance{..}|Constraint::CurveCoincident{..}|Constraint::CurveTangent{..}|Constraint::CurveContinuity{..}|Constraint::CurveLength{..}|Constraint::CurveControlPoint{..} => curve_constraints::one(constraint,view)?,
    })
}

fn side_distance<S: DifferentiableScalar>(point: Vector3<S>, start: Vector3<S>, end: Vector3<S>, side: crate::constraints::DistanceSide, normal: rcmg_core::XYZ<f32>) -> S {
    if side == crate::constraints::DistanceSide::Unsigned {
        return point_line_distance(point, start, end);
    }
    let direction = normalize(end.sub(start.clone()));
    let normal = Vector3::constant(f64::from(normal.x), f64::from(normal.y), f64::from(normal.z));
    let signed = point.sub(start).dot(&normal.cross(&direction));
    match side { crate::constraints::DistanceSide::Left => signed, crate::constraints::DistanceSide::Right => -signed, crate::constraints::DistanceSide::Unsigned => unreachable!() }
}

fn tangent<S: DifferentiableScalar>(view:&EntityState<'_,S>,a:crate::constraints::types::EntityId,b:crate::constraints::types::EntityId,at:Option<crate::constraints::types::EntityId>)->Result<Vec<S>,ConstraintError>{
    let mut result=match(view.entity(a)?,view.entity(b)?){
        (GeometricEntity::Circle{..}|GeometricEntity::Arc{..},GeometricEntity::Circle{..}|GeometricEntity::Arc{..})=>{let(ca,ra)=view.circle(a)?;let(cb,rb)=view.circle(b)?;alloc::vec![distance(ca,cb)-ra-rb]},
        (GeometricEntity::Line{..},GeometricEntity::Circle{..}|GeometricEntity::Arc{..})=>line_circle_tangent(view,a,b)?,
        (GeometricEntity::Circle{..}|GeometricEntity::Arc{..},GeometricEntity::Line{..})=>line_circle_tangent(view,b,a)?,
        _=>return Err(ConstraintError::InvalidConstraint("不支持的相切实体组合")),
    };
    if let Some(point)=at{let value=view.point(point)?;result.push(curve_distance(view,a,value.clone())?);result.push(curve_distance(view,b,value)?);}Ok(result)
}
fn line_circle_tangent<S:DifferentiableScalar>(view:&EntityState<'_,S>,line:crate::constraints::types::EntityId,circle:crate::constraints::types::EntityId)->Result<Vec<S>,ConstraintError>{let(start,end)=view.line(line)?;let(center,radius)=view.circle(circle)?;Ok(alloc::vec![point_line_distance(center,start,end)-radius])}
fn curve_distance<S:DifferentiableScalar>(view:&EntityState<'_,S>,id:crate::constraints::types::EntityId,value:Vector3<S>)->Result<S,ConstraintError>{match view.entity(id)?{GeometricEntity::Line{..}=>{let(start,end)=view.line(id)?;Ok(point_line_distance(value,start,end))},GeometricEntity::Circle{..}|GeometricEntity::Arc{..}=>{let(center,radius)=view.circle(id)?;Ok(distance(value,center)-radius)},_=>Err(ConstraintError::InvalidConstraint("实体不是可相切解析曲线"))}}
