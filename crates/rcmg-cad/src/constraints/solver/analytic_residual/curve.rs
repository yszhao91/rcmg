//! 参数曲线在可微标量上的求值、Jet、弧长和控制元素。

use rcmg_curve::{ParametricCurve};

use alloc::vec::Vec;
use core::f64::consts::TAU;
use rcmg_calculus::DifferentiableScalar;

use super::geometry::{EntityState, Vector3, normalize};
use crate::constraints::solver::ConstraintError;
use crate::constraints::types::{EntityId, GeometricEntity};
use rcmg_curve::CurveControl;

pub(super) struct ScalarCurveJet<S> { pub point:Vector3<S>, pub first:Vector3<S>, pub second:Vector3<S> }

pub(super) fn sample<S:DifferentiableScalar>(view:&EntityState<'_,S>,curve:EntityId,parameter:EntityId)->Result<ScalarCurveJet<S>,ConstraintError>{
    let value=view.parameter(parameter)?;jet(view,curve,value)
}

pub(super) fn jet<S:DifferentiableScalar>(view:&EntityState<'_,S>,id:EntityId,parameter:S)->Result<ScalarCurveJet<S>,ConstraintError>{
    let (minimum,maximum)=domain(view,id)?;let span=(maximum.value()-minimum.value()).abs();let step=(span*1.0e-4).max(1.0e-5);
    let point=point_at(view,id,parameter.clone())?;
    let before=point_at(view,id,parameter.clone()-S::constant(step))?;
    let after=point_at(view,id,parameter+S::constant(step))?;
    let first=after.clone().sub(before.clone()).scale(S::constant(0.5/step));
    let second=after.sub(point.clone().scale(S::constant(2.0))).add(before).scale(S::constant(1.0/(step*step)));
    Ok(ScalarCurveJet{point,first,second})
}

pub(super) fn length<S:DifferentiableScalar>(view:&EntityState<'_,S>,id:EntityId)->Result<S,ConstraintError>{
    let(start,end)=domain(view,id)?;let step=(end.clone()-start.clone())/S::constant(64.0);let mut sum=S::constant(0.0);
    for index in 0..=64{let weight=if index==0||index==64{1.0}else if index%2==0{2.0}else{4.0};let parameter=start.clone()+step.clone()*S::constant(index as f64);sum=sum+S::constant(weight)*jet(view,id,parameter)?.first.length();}
    Ok(sum*step.abs()/S::constant(3.0))
}

pub(super) fn control_point<S:DifferentiableScalar>(view:&EntityState<'_,S>,id:EntityId,control:CurveControl)->Result<Vector3<S>,ConstraintError>{
    let offset=view.entity_offset(id)?;let curve=curve(view,id)?;
    let point=match(curve,control){
        (ParametricCurve::Line{..},CurveControl::Start)|(ParametricCurve::RationalQuadratic{..},CurveControl::Start)=>view.vector_at(offset)?,
        (ParametricCurve::CircularArc{..},CurveControl::Start)=>view.vector_at(offset+3)?,
        (ParametricCurve::Line{..},CurveControl::End)=>view.vector_at(offset+3)?,
        (ParametricCurve::CircularArc{..},CurveControl::End)|(ParametricCurve::RationalQuadratic{..},CurveControl::End)=>view.vector_at(offset+6)?,
        (ParametricCurve::Circle{..},CurveControl::Center)|(ParametricCurve::CircularArc{..},CurveControl::Center)|(ParametricCurve::Ellipse{..},CurveControl::Center)|(ParametricCurve::EllipticArc{..},CurveControl::Center)|(ParametricCurve::Hyperbola{..},CurveControl::Center)|(ParametricCurve::Parabola{..},CurveControl::Center)=>view.vector_at(offset)?,
        (ParametricCurve::Circle{..},CurveControl::Rim)=>view.vector_at(offset+3)?,
        (ParametricCurve::Parabola{..}|ParametricCurve::Ellipse{..}|ParametricCurve::EllipticArc{..}|ParametricCurve::Hyperbola{..},CurveControl::Major)=>view.vector_at(offset)?.add(view.vector_at(offset+3)?),
        (ParametricCurve::Parabola{..}|ParametricCurve::Ellipse{..}|ParametricCurve::EllipticArc{..}|ParametricCurve::Hyperbola{..},CurveControl::Minor)=>view.vector_at(offset)?.add(view.vector_at(offset+6)?),
        (ParametricCurve::RationalQuadratic{..},CurveControl::Control(1))=>view.vector_at(offset+3)?,
        (ParametricCurve::Bezier{control_points}|ParametricCurve::BSpline{control_points,..},CurveControl::Control(index))if index<control_points.len()=>view.vector_at(offset+index*3)?,
        (_,CurveControl::Start)=>{let(start,_)=domain(view,id)?;point_at(view,id,start)?},
        (_,CurveControl::End)=>{let(_,end)=domain(view,id)?;point_at(view,id,end)?},
        _=>return Err(ConstraintError::InvalidConstraint("曲线不存在指定控制元素")),
    };Ok(point)
}

fn point_at<S:DifferentiableScalar>(view:&EntityState<'_,S>,id:EntityId,parameter:S)->Result<Vector3<S>,ConstraintError>{
    let offset=view.entity_offset(id)?;let curve=curve(view,id)?;let parameter=normalized_parameter(view,id,parameter)?;
    Ok(match curve{
        ParametricCurve::Line{..}=>lerp(view.vector_at(offset)?,view.vector_at(offset+3)?,parameter),
        ParametricCurve::Circle{normal,..}=>circular_point(view.vector_at(offset)?,view.vector_at(offset+3)?,constant_vector(normal),parameter),
        ParametricCurve::CircularArc{normal,clockwise,..}=>{let center=view.vector_at(offset)?;let start=view.vector_at(offset+3)?;let end=view.vector_at(offset+6)?;let span=circular_span(center.clone(),start.clone(),end,constant_vector(normal),*clockwise);circular_point(center,start,constant_vector(normal),span*parameter)},
        ParametricCurve::Parabola{..}=>view.vector_at(offset)?.add(view.vector_at(offset+3)?.scale(parameter.clone()*parameter.clone())).add(view.vector_at(offset+6)?.scale(parameter)),
        ParametricCurve::Hyperbola{branch,..}=>view.vector_at(offset)?.add(view.vector_at(offset+3)?.scale(S::constant(f64::from(*branch))*parameter.clone().cosh())).add(view.vector_at(offset+6)?.scale(parameter.sinh())),
        ParametricCurve::RationalQuadratic{weight,..}=>rational_quadratic(view.vector_at(offset)?,view.vector_at(offset+3)?,view.vector_at(offset+6)?,f64::from(*weight),parameter),
        ParametricCurve::Ellipse{..}=>view.vector_at(offset)?.add(view.vector_at(offset+3)?.scale(parameter.clone().cos())).add(view.vector_at(offset+6)?.scale(parameter.sin())),
        ParametricCurve::EllipticArc{clockwise,..}=>{let start=view.value(offset+9)?;let end=view.value(offset+10)?;let angle=start.clone()+directed_span(start,end,*clockwise)*parameter;view.vector_at(offset)?.add(view.vector_at(offset+3)?.scale(angle.clone().cos())).add(view.vector_at(offset+6)?.scale(angle.sin()))},
        ParametricCurve::Bezier{control_points}=>{let points=(0..control_points.len()).map(|index|view.vector_at(offset+index*3)).collect::<Result<Vec<_>,_>>()?;de_casteljau(points,parameter)},
        ParametricCurve::BSpline{degree,control_points,knots,weights,..}=>{let points=(0..control_points.len()).map(|index|view.vector_at(offset+index*3)).collect::<Result<Vec<_>,_>>()?;rational_bspline(*degree,&points,knots,weights,parameter)},
    })
}

fn domain<S:DifferentiableScalar>(view:&EntityState<'_,S>,id:EntityId)->Result<(S,S),ConstraintError>{let offset=view.entity_offset(id)?;Ok(match curve(view,id)?{ParametricCurve::Line{..}|ParametricCurve::CircularArc{..}|ParametricCurve::EllipticArc{..}|ParametricCurve::RationalQuadratic{..}|ParametricCurve::Bezier{..}=>(S::constant(0.0),S::constant(1.0)),ParametricCurve::Circle{..}|ParametricCurve::Ellipse{..}=>(S::constant(0.0),S::constant(TAU)),ParametricCurve::Parabola{..}|ParametricCurve::Hyperbola{..}=>(view.value(offset+9)?,view.value(offset+10)?),ParametricCurve::BSpline{degree,control_points,knots,..}=>(S::constant(f64::from(knots[*degree])),S::constant(f64::from(knots[control_points.len()]))),})}

fn normalized_parameter<S:DifferentiableScalar>(view:&EntityState<'_,S>,id:EntityId,value:S)->Result<S,ConstraintError>{let(start,end)=domain(view,id)?;let periodic=matches!(curve(view,id)?,ParametricCurve::Circle{..}|ParametricCurve::Ellipse{..}|ParametricCurve::BSpline{closed:true,..});if periodic{let numeric=start.value()+(value.value()-start.value()).rem_euclid(end.value()-start.value());let original=value.value();Ok(value+S::constant(numeric-original))}else if value.value()<start.value(){Ok(start)}else if value.value()>end.value(){Ok(end)}else{Ok(value)}}
fn curve<'a,S:DifferentiableScalar>(view:&'a EntityState<'_,S>,id:EntityId)->Result<&'a ParametricCurve,ConstraintError>{match view.entity(id)?{GeometricEntity::Curve(curve)=>Ok(curve),_=>Err(ConstraintError::InvalidConstraint("实体不是参数曲线"))}}
fn constant_vector<S:DifferentiableScalar>(value:&rcmg_core::XYZ<f32>)->Vector3<S>{Vector3::constant(f64::from(value.x),f64::from(value.y),f64::from(value.z))}
fn lerp<S:DifferentiableScalar>(start:Vector3<S>,end:Vector3<S>,parameter:S)->Vector3<S>{start.clone().scale(S::constant(1.0)-parameter.clone()).add(end.scale(parameter))}
fn circular_axes<S:DifferentiableScalar>(center:Vector3<S>,rim:Vector3<S>,normal:Vector3<S>)->(Vector3<S>,Vector3<S>){let radial=rim.sub(center);let perpendicular=normalize(normal).cross(&radial);let second=normalize(perpendicular).scale(radial.length());(radial,second)}
fn circular_point<S:DifferentiableScalar>(center:Vector3<S>,rim:Vector3<S>,normal:Vector3<S>,angle:S)->Vector3<S>{let(u,v)=circular_axes(center.clone(),rim,normal);center.add(u.scale(angle.clone().cos())).add(v.scale(angle.sin()))}
fn circular_span<S:DifferentiableScalar>(center:Vector3<S>,start:Vector3<S>,end:Vector3<S>,normal:Vector3<S>,clockwise:bool)->S{let(u,v)=circular_axes(center.clone(),start,normal);let relative=end.sub(center);let radius=u.dot(&u);let angle=(relative.dot(&v)/radius.clone()).atan2(relative.dot(&u)/radius);adjust_span(angle,clockwise)}
fn directed_span<S:DifferentiableScalar>(start:S,end:S,clockwise:bool)->S{adjust_span(end-start,clockwise)}
fn adjust_span<S:DifferentiableScalar>(angle:S,clockwise:bool)->S{let original=angle.value();let numeric=if clockwise{-(-original).rem_euclid(TAU)}else{original.rem_euclid(TAU)};angle+S::constant(numeric-original)}
fn rational_quadratic<S:DifferentiableScalar>(start:Vector3<S>,control:Vector3<S>,end:Vector3<S>,weight:f64,t:S)->Vector3<S>{let inverse=S::constant(1.0)-t.clone();let a=inverse.clone()*inverse.clone();let b=S::constant(2.0*weight)*inverse*t.clone();let c=t.clone()*t;start.scale(a.clone()).add(control.scale(b.clone())).add(end.scale(c.clone())).scale(S::constant(1.0)/(a+b+c))}
fn de_casteljau<S:DifferentiableScalar>(mut points:Vec<Vector3<S>>,t:S)->Vector3<S>{for level in 1..points.len(){for index in 0..points.len()-level{points[index]=lerp(points[index].clone(),points[index+1].clone(),t.clone());}}points.remove(0)}
fn rational_bspline<S:DifferentiableScalar>(degree:usize,points:&[Vector3<S>],knots:&[f32],weights:&[f32],t:S)->Vector3<S>{let mut numerator=Vector3::constant(0.0,0.0,0.0);let mut denominator=S::constant(0.0);for index in 0..points.len(){let weighted=basis(index,degree,knots,t.clone(),points.len())*S::constant(f64::from(weights[index]));numerator=numerator.add(points[index].clone().scale(weighted.clone()));denominator=denominator+weighted;}if denominator.value().abs()<=1.0e-8{points[0].clone()}else{numerator.scale(S::constant(1.0)/denominator)}}
fn basis<S:DifferentiableScalar>(index:usize,degree:usize,knots:&[f32],t:S,count:usize)->S{if degree==0{return S::constant(if(knots[index]as f64<=t.value()&&t.value()<knots[index+1]as f64)||(index+1==count&&t.value()==knots[count]as f64){1.0}else{0.0});}let left_den=knots[index+degree]-knots[index];let right_den=knots[index+degree+1]-knots[index+1];let left=if left_den.abs()<=1.0e-8{S::constant(0.0)}else{(t.clone()-S::constant(f64::from(knots[index])))/S::constant(f64::from(left_den))*basis(index,degree-1,knots,t.clone(),count)};let right=if right_den.abs()<=1.0e-8{S::constant(0.0)}else{(S::constant(f64::from(knots[index+degree+1]))-t.clone())/S::constant(f64::from(right_den))*basis(index+1,degree-1,knots,t,count)};left+right}
