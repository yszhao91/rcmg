//! 已有平面嵌入闭行走的双生枝抵消；不按坐标、面积或采样猜测桥。
use alloc::vec::Vec;

/// 闭行走的索引、双生或标记缓存无效。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TwinWalkError;

/// 保持原顺序，移除同一闭行走内成对出现的相反半边。
///
/// 调用者先证原平面嵌入的next、端点和原生参数关系；本核仅管理身份。
/// 真闭曲线的twin位于另一walk，不能抵消。marks在整次事件分配一次，
/// stamp须唯一且非usize::MAX；工作量O(walk)，不逐环重置整张图。
pub fn net_twin_walk(
    walk: &[usize],
    marks: &mut [usize],
    stamp: usize,
    twin: impl Fn(usize) -> Option<usize>,
) -> Result<Vec<usize>, TwinWalkError> {
    if stamp == usize::MAX {
        return Err(TwinWalkError);
    }
    for &at in walk {
        let mark = marks.get_mut(at).ok_or(TwinWalkError)?;
        if *mark == stamp {
            return Err(TwinWalkError);
        }
        *mark = stamp;
    }
    let mut result = Vec::with_capacity(walk.len());
    for &at in walk {
        if let Some(other) = twin(at) {
            if other == at || other >= marks.len() || twin(other) != Some(at) {
                return Err(TwinWalkError);
            }
            if marks[other] == stamp {
                continue;
            }
        }
        result.push(at);
    }
    Ok(result)
}
