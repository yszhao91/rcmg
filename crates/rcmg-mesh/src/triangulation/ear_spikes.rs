//! 原弱轮廓的精确回折约消：只删除相反方向重走的同一线段，不焊接近点。

use super::super::PlanarPolygonVertex;
use super::super::control::{PolygonWorkError, charge};
use alloc::vec::Vec;

/// 保留前端原 occurrence；被删两边互为精确反向，材料绕数逐点不变。
/// 返回值仅证明本轮实际约消；小于三点时不能凭空把无证退化输入当成功。
pub(super) fn peel<T, E>(
    vertices: &[PlanarPolygonVertex<T>],
    polygon: &mut Vec<usize>,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<bool, PolygonWorkError<E>> {
    let mut peeled = false;
    while polygon.len() >= 3 {
        let mut found = None;
        for current in 0..polygon.len() {
            charge(work, 1)?;
            let previous = (current + polygon.len() - 1) % polygon.len();
            let next = (current + 1) % polygon.len();
            if vertices[polygon[previous]].point == vertices[polygon[next]].point {
                found = Some((current, next));
                break;
            }
        }
        let Some((current, next)) = found else {
            break;
        };
        // 两次Vec移位工作在任何修改前计费；失败不退款，也不尝试其它路径。
        charge(work, polygon.len())?;
        charge(work, polygon.len())?;
        let first = current.max(next);
        let second = current.min(next);
        polygon.remove(first);
        polygon.remove(second);
        peeled = true;
    }
    Ok(peeled)
}
