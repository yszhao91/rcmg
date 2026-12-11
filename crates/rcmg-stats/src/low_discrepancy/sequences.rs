//! 固定互质基数的Halton与固定总数Hammersley，共用唯一数字反转正文。
use super::{RadicalInverse, SamplingError, radical_inverse::checked_index};
use rcmg_core::{XY, XYZ};

/// 二维未扰乱Halton，固定基数2/3；含第0点，序号0..2^32-1，无分配。
/// 任意前缀不是Sobol数字网，不能据此宣称幂次格均衡或独立随机样本。
pub fn halton2(index: u64) -> Result<XY<f64>, SamplingError> {
    let i = checked_index(index)?;
    Ok(XY::new(
        RadicalInverse::TWO.sample_u32(i),
        RadicalInverse::THREE.sample_u32(i),
    ))
}
/// 三维未扰乱Halton，固定基数2/3/5；输出原`XYZ<f64>`，不是游戏Vec3包装。
pub fn halton3(index: u64) -> Result<XYZ<f64>, SamplingError> {
    let i = checked_index(index)?;
    Ok(XYZ::new(
        RadicalInverse::TWO.sample_u32(i),
        RadicalInverse::THREE.sample_u32(i),
        RadicalInverse::FIVE.sample_u32(i),
    ))
}
/// 二维Hammersley有限点集：(index/count, radical_inverse_base2(index))。
/// count必须在1..=2^32，index<count；改变count会改变第一坐标，不是可随意延长的前缀序列。
pub fn hammersley2(index: u64, count: u64) -> Result<XY<f64>, SamplingError> {
    if count == 0 || count > 1_u64 << 32 {
        return Err(SamplingError::InvalidCount);
    }
    let i = checked_index(index)?;
    if index >= count {
        return Err(SamplingError::IndexOutsideSet);
    }
    Ok(XY::new(
        index as f64 / count as f64,
        RadicalInverse::TWO.sample_u32(i),
    ))
}

/// 将同一Hammersley点集投影到+Z单位半球，按立体角均匀；不是余弦加权分布。
/// 仅返回无量纲单位方向，独立点查询不分配、不截断来源序号。
pub fn hammersley_hemisphere(index: u64, count: u64) -> Result<XYZ<f64>, SamplingError> {
    let p = hammersley2(index, count)?;
    let z = 1. - p.x;
    let radius = ((1. - z) * (1. + z)).sqrt();
    let phi = core::f64::consts::TAU * p.y;
    Ok(XYZ::new(radius * phi.cos(), radius * phi.sin(), z))
}
