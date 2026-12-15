//! 显示原参数对应的采样点与目标点，避免反求参数时只有数字变化。
//! 标记是米制场景内的显示符号；不以显示距离替代原求解残差。
use crate::model::{Label, Scene, line, xyz};
use rcmg_cad::constraints::{Constraint, GeometricEntity as Entity};

pub(super) fn append(
    scene: &mut Scene,
    entities: &[Entity],
    constraint: &Constraint,
    color: &'static str,
) {
    let (Constraint::PointOnCurve {
        point,
        curve,
        parameter,
    }
    | Constraint::PointCurveDistance {
        point,
        curve,
        parameter,
        ..
    }) = constraint
    else {
        return;
    };
    let (Entity::Point(goal), Entity::Curve(curve), Entity::Parameter(parameter)) = (
        &entities[point.0],
        &entities[curve.0],
        &entities[parameter.0],
    ) else {
        unreachable!("原求解器已验证PointOnCurve实体类型");
    };
    let value = parameter.resolved();
    let at = xyz(curve.point_at(value));
    scene.lines.push(line(vec![at, xyz(*goal)], color));
    // 空心菱形区分参数采样位置q(t)与目标点原十字；不复制曲线求值。
    let r = 0.04;
    scene.lines.push(line(
        vec![
            [at[0] - r, at[1], at[2]],
            [at[0], at[1] + r, at[2]],
            [at[0] + r, at[1], at[2]],
            [at[0], at[1] - r, at[2]],
            [at[0] - r, at[1], at[2]],
        ],
        color,
    ));
    scene.labels.push(Label {
        point: at,
        text: format!("q({value:.4})"),
    });
}
