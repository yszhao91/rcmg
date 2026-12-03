//! 有界数组适配共用准入，不代替各数学内核的数值判断。
pub(super) const MAX_SAMPLES: usize = 65_536;

pub(super) fn finite(values: &[f64]) -> Result<(), String> {
    if values.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err("NonFiniteData".into())
    }
}

/// 先收费后分配；调用数只表示高层工作项，不声称计量核内部指令或传输内存。
pub(super) fn output(
    input: usize,
    count: usize,
    width: usize,
    max_work: u32,
) -> Result<Vec<f64>, String> {
    if count > MAX_SAMPLES {
        return Err("SampleCapacity".into());
    }
    let length = count.checked_mul(width).ok_or("Capacity")?;
    let work = input
        .checked_add(length)
        .and_then(|value| value.checked_add(count))
        .ok_or("Capacity")?;
    if work > max_work as usize {
        return Err("WorkBudgetExceeded".into());
    }
    let mut result = Vec::new();
    result.try_reserve_exact(length).map_err(|_| "Allocation")?;
    Ok(result)
}
