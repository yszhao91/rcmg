//! 直接向模型返回求解器声明的字段与可重放样例，不另列关系白名单。
use rcmg_cad::constraints::Constraint;
use serde_json::{Value, json};
pub(super) fn help() -> Value {
    let point = |x: f32, y: f32| json!({"Point":{"x":x,"y":y,"z":0.}});
    json!({
     "units":"m, rad. EntityId is a zero-based array index. XYZ = {x,y,z}. Normal vectors are dimensionless.",
     "relations":Constraint::relation_fields(),"shape_inputs":rcmg_cad::constraints::ConstraintSystem::shape_inputs(),
     "format":"One externally tagged object per entity and constraint. Optional references may be null. Use the example directly with rcmg_solve.",
     "entities":{"Point":"XYZ","Line":["start","end"],"Circle":["center","radius","normal"],"Arc":["center","radius","start_angle","end_angle","normal"],
     "Curve":["Line","Circle","CircularArc","Parabola","Hyperbola","RationalQuadratic","Ellipse","EllipticArc","Bezier","BSpline"],
     "Parameter":["value","minimum","maximum","periodic"]},
     "enums":{"AngleBranch":["Minor","Reflex","CounterClockwise","Clockwise"],"TangentMode":["External","Internal"],"TangentAlignment":["Any","Same","Opposite"],"ConstraintAxis":["X","Y","Z"],"ContinuityOrder":["G0","G1","G2"],"DistanceSide":["Unsigned","Left","Right"]},
     "example":{"entities":[point(4.,0.),point(-4.,0.),point(0.,-2.)],"fixed":[0,1],
      "constraints":[{"LockCoordinate":{"entity":2,"axis":"X","value":0.}},{"LockCoordinate":{"entity":2,"axis":"Z","value":0.}},
        {"ArcSagittaPoints":{"center":2,"start":0,"end":1,"plane_normal":{"x":0.,"y":0.,"z":1.},"branch":"Minor","sagitta_m":2.}}]},
     "budget":"128 entities, 384 scalars, 256 constraints, max degree 32 for B-splines, 128 control points per curve"
    })
}
