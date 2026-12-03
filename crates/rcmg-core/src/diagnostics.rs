//! 算法阶段的可选耗时诊断；不拥有计算数据、调度或业务状态。
//! 兼容已有诊断协议的环境变量和输出前缀，不依赖布尔或领域算法。
//!
//! `begin`/`stage` 是同一守卫的起止记录，父阶段时间包含子阶段。
//! 分析时同级相加、父级减直属子级得到自身时间，不能把嵌套段重复累加。
//! 多次调用按单线程起止顺序归属；没有额外全局事务状态或第二计时器。

/// 离开作用域时输出阶段耗时的守卫。
pub struct AlgorithmStageTrace {
    #[cfg(feature = "std")]
    name: &'static str,
    #[cfg(feature = "std")]
    started: Option<std::time::Instant>,
}

impl Drop for AlgorithmStageTrace {
    fn drop(&mut self) {
        #[cfg(feature = "std")]
        if let Some(started) = self.started {
            eprintln!("RCMG boolean stage {}: {:?}", self.name, started.elapsed());
        }
    }
}

/// 创建一个默认关闭的阶段追踪守卫。
pub fn stage(name: &'static str) -> AlgorithmStageTrace {
    #[cfg(feature = "std")]
    let started = timing_enabled().then(|| {
        let started = std::time::Instant::now();
        eprintln!("RCMG boolean begin {name}");
        started
    });
    #[cfg(not(feature = "std"))]
    let _ = name;
    AlgorithmStageTrace {
        #[cfg(feature = "std")]
        name,
        #[cfg(feature = "std")]
        started,
    }
}

/// 记录与阶段对应的输入规模、输出规模及精度；不采样时间或修改计算策略。
pub fn data(arguments: core::fmt::Arguments<'_>) {
    #[cfg(feature = "std")]
    if timing_enabled() {
        eprintln!("RCMG boolean data {arguments}");
    }
    #[cfg(not(feature = "std"))]
    let _ = arguments;
}

/// 返回是否启用了不包含几何明细的阶段计时。
#[cfg(feature = "std")]
pub fn timing_enabled() -> bool {
    std::env::var_os("RCMG_TRACE_BOOLEAN").is_some()
        || std::env::var_os("RCMG_TRACE_BOOLEAN_TIMING").is_some()
}

/// `no_std` 构建不产生阶段计时。
#[cfg(not(feature = "std"))]
pub const fn timing_enabled() -> bool {
    false
}
