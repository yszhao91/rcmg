//! 分段恒定供需下的有限容量库存积分。时间段的划分由调用方持有。

/// 单个时间段结束时的库存、溢出及未满足的需求量。三个字段均为数量单位。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StorageBalance {
    /// 段末实际库存，位于闭区间 [0, capacity]。
    pub remaining: f64,
    /// 库存满后无法接收的净供应。
    pub spilled: f64,
    /// 库存耗尽后无法交付的净需求。
    pub unmet: f64,
}

/// 输入或结果超出有限非负库存模型的定义域。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageError {
    /// 库存或容量非有限、为负，或初始库存超过容量。
    InvalidStock,
    /// 供应率或需求率非有限或为负。
    InvalidRate,
    /// 时间长度非有限或为负。
    InvalidDuration,
    /// 此段净流量乘以时间超过 f64 有限表示。
    QuantityOverflow,
}

/// 积分一个恒定供需的时间段，供应优先满足同时发生的需求，差额流入或流出库存。
///
/// 初值、容量和结果用同一数量单位；速率为数量/秒，时长为秒。调用者在每次
/// 供需变化处分段，按时间顺序传递 remaining。假定无损耗、无独立充放速率限制。
/// 容量允许为零，此时仅允许同期供应直接满足需求。计算每段采用 f64 舍入。
///
/// ```
/// use rcmg_calculus::bounded_storage::integrate_storage_step;
///
/// // 120 秒光照段，输入/负载以 W 计；再经过 90 秒零发电段，库存与短缺以 J 计。
/// let day = integrate_storage_step(200., 1000., 15., 5., 120.).unwrap();
/// assert_eq!((day.remaining, day.spilled), (1000., 400.));
/// let dark = integrate_storage_step(day.remaining, 1000., 0., 12., 90.).unwrap();
/// assert_eq!((dark.remaining, dark.unmet), (0., 80.));
/// ```
pub fn integrate_storage_step(
    initial: f64,
    capacity: f64,
    supply_per_second: f64,
    demand_per_second: f64,
    duration_seconds: f64,
) -> Result<StorageBalance, StorageError> {
    if !initial.is_finite() || !capacity.is_finite() || initial < 0. || initial > capacity {
        return Err(StorageError::InvalidStock);
    }
    if !supply_per_second.is_finite()
        || !demand_per_second.is_finite()
        || supply_per_second < 0.
        || demand_per_second < 0.
    {
        return Err(StorageError::InvalidRate);
    }
    if !duration_seconds.is_finite() || duration_seconds < 0. {
        return Err(StorageError::InvalidDuration);
    }
    // 先减速率，等量进出时可避免分别累积两个巨大通量造成伪溢出。
    let net = (supply_per_second - demand_per_second) * duration_seconds;
    if !net.is_finite() {
        return Err(StorageError::QuantityOverflow);
    }
    let (remaining, spilled, unmet) = if net > 0. {
        // 满仓附近先从容量减较大的加数。这样容量与净供应相等时仍保留
        // 很小的初始库存；初始库存接近容量时也保留很小的净供应。
        let spill = initial.min(net) - (capacity - initial.max(net));
        if spill > 0. {
            (capacity, spill, 0.)
        } else {
            ((initial + net).min(capacity), 0., 0.)
        }
    } else {
        let balance = initial + net;
        (balance.max(0.), 0., (-balance).max(0.))
    };
    Ok(StorageBalance {
        remaining,
        spilled,
        unmet,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saturation_keeps_small_spill_in_either_input_order() {
        let capacity = (1_u64 << 53) as f64;
        for (initial, supply) in [(0.25, capacity), (capacity, 0.25)] {
            let balance = integrate_storage_step(initial, capacity, supply, 0., 1.).unwrap();
            assert_eq!(balance.remaining, capacity);
            assert_eq!(balance.spilled, 0.25);
        }
    }

    #[test]
    fn supply_cycles_and_material_balance() {
        // 独立逐秒收支账，逐步结算所有整数组合，核验耗尽、溢出及零容量。
        for capacity in 0..=6 {
            for initial in 0..=capacity {
                for supply in 0..=3 {
                    for demand in 0..=3 {
                        let (mut stock, mut lost, mut missing) = (initial, 0, 0);
                        for seconds in 0..=5 {
                            let step = integrate_storage_step(
                                initial as f64,
                                capacity as f64,
                                supply as f64,
                                demand as f64,
                                seconds as f64,
                            )
                            .unwrap();
                            assert_eq!(
                                (step.remaining, step.spilled, step.unmet),
                                (stock as f64, lost as f64, missing as f64)
                            );
                            stock += supply;
                            let used = stock.min(demand);
                            stock -= used;
                            missing += demand - used;
                            lost += (stock - capacity).max(0);
                            stock = stock.min(capacity);
                        }
                    }
                }
            }
        }
        let filled = integrate_storage_step(0.25, 1., 0.5, 0.125, 3.).unwrap();
        let drained = integrate_storage_step(filled.remaining, 1., 0., 0.5, 3.).unwrap();
        assert_eq!((filled.spilled, drained.unmet), (0.375, 0.5));
    }

    #[test]
    fn rejects_invalid_state_and_unrepresentable_net_quantity() {
        assert_eq!(
            integrate_storage_step(2., 1., 0., 0., 0.),
            Err(StorageError::InvalidStock)
        );
        assert_eq!(
            integrate_storage_step(0., 1., f64::NAN, 0., 1.),
            Err(StorageError::InvalidRate)
        );
        assert_eq!(
            integrate_storage_step(0., 1., 0., 0., -1.),
            Err(StorageError::InvalidDuration)
        );
        assert_eq!(
            integrate_storage_step(0., 1., f64::MAX, 0., 2.),
            Err(StorageError::QuantityOverflow)
        );
        assert_eq!(
            integrate_storage_step(0.5, 1., f64::MAX, f64::MAX, 2.)
                .unwrap()
                .remaining,
            0.5
        );
    }
}
