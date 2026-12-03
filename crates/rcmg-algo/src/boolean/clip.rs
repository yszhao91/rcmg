//! BSP三角裁剪：共用前/后半空间遍历，共面仍须经过剩余分割平面。
use super::BooleanError;
use alloc::vec::Vec;
use rcmg_spatial::{
    PlaneBspBuildError,
    bsp_tree::{BSPNode, Triangle, TriangleClassification},
};

/// 结果保留的共面朝向；策略只决定当前平面的单侧归属，不提前发布面片。
#[derive(Debug, Clone, Copy)]
pub(super) enum CoplanarPolicy {
    Discard,
    KeepSame,
    KeepOpposite,
}

pub(super) fn outside(
    triangles: &[Triangle],
    node: &BSPNode,
    tolerance: f32,
    policy: CoplanarPolicy,
) -> Result<Vec<Triangle>, BooleanError> {
    collect(triangles, node, tolerance, policy, false)
}

pub(super) fn inside(
    triangles: &[Triangle],
    node: &BSPNode,
    tolerance: f32,
    policy: CoplanarPolicy,
) -> Result<Vec<Triangle>, BooleanError> {
    collect(triangles, node, tolerance, policy, true)
}

fn collect(
    triangles: &[Triangle],
    node: &BSPNode,
    tolerance: f32,
    policy: CoplanarPolicy,
    inside: bool,
) -> Result<Vec<Triangle>, BooleanError> {
    let mut output = Vec::new();
    for &triangle in triangles {
        clip(triangle, node, tolerance, policy, inside, &mut output)?;
    }
    Ok(output)
}

fn clip(
    triangle: Triangle,
    node: &BSPNode,
    tolerance: f32,
    policy: CoplanarPolicy,
    inside: bool,
    output: &mut Vec<Triangle>,
) -> Result<(), BooleanError> {
    // 有子树时继续按有限材料域裁剪；只有叶侧才具有内/外语义。
    let mut visit = |triangle, back| -> Result<(), BooleanError> {
        let child = if back { &node.back } else { &node.front };
        if let Some(child) = child {
            clip(triangle, child, tolerance, policy, inside, output)?;
        } else if back == inside {
            output.push(triangle);
        }
        Ok(())
    };
    match triangle
        .classify(&node.plane, f64::from(tolerance))
        .map_err(bsp_error)?
    {
        TriangleClassification::Front => visit(triangle, false)?,
        TriangleClassification::Back => visit(triangle, true)?,
        TriangleClassification::Coplanar => {
            let retained_side = keep_coplanar(triangle, node, policy)?;
            visit(triangle, retained_side == inside)?;
        }
        TriangleClassification::Spanning => {
            // 相交计算只执行一次，前后面片共享同一交点与来源绕序。
            let split = rcmg_spatial::split_triangle(&triangle, &node.plane, f64::from(tolerance))
                .map_err(bsp_error)?;
            for front in split.front {
                visit(front, false)?;
            }
            for back in split.back {
                visit(back, true)?;
            }
        }
    }
    Ok(())
}

fn keep_coplanar(
    triangle: Triangle,
    node: &BSPNode,
    policy: CoplanarPolicy,
) -> Result<bool, BooleanError> {
    let same = triangle
        .plane()
        .map_err(bsp_error)?
        .ok_or(BooleanError::InvalidGeometry)?
        .normal()
        .dot(node.plane.normal())
        >= 0.0;
    Ok(matches!(
        (policy, same),
        (CoplanarPolicy::KeepSame, true) | (CoplanarPolicy::KeepOpposite, false)
    ))
}

pub(super) fn bsp_error(error: PlaneBspBuildError) -> BooleanError {
    match error {
        PlaneBspBuildError::InvalidPrimitive | PlaneBspBuildError::InvalidOptions => {
            BooleanError::InvalidGeometry
        }
        _ => BooleanError::NumericalError,
    }
}

pub(super) fn reversed(mut triangle: Triangle) -> Triangle {
    triangle.vertices.swap(1, 2);
    triangle
}
