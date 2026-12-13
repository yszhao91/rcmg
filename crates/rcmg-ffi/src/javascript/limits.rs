//! JS计数保留原Number后再准入，不能先经u32 ABI回绕或截断。
use std::string::String;
pub(super) fn count(value: f64) -> Result<u32, String> {
    if !value.is_finite() || value.fract() != 0. || !(0. ..=u32::MAX as f64).contains(&value) {
        return Err("options: counts must be finite integers in 0..=u32::MAX".into());
    }
    Ok(value as u32)
}
