//! 绑定面板坐标系的制造切割类型与验证。

extern crate alloc;

use alloc::{collections::BTreeMap, string::String, vec::Vec};
use rcmg_core::XYZ;

use super::{SheetMetalPanel, SheetMetalUnfoldError};

/// 绑定到某张面板坐标系的制造切割轮廓。
#[derive(Debug, Clone, PartialEq)]
pub struct SheetMetalCutout {
    /// 切割轮廓的稳定标识。
    pub id: String,
    /// 定义轮廓局部坐标系的参考面板标识。
    pub reference_panel: String,
    /// 参考面板局部三维坐标系中的闭合边界。
    pub boundary: Vec<XYZ<f32>>,
}

/// 已投影到最终展开坐标系的制造切割轮廓。
#[derive(Debug, Clone, PartialEq)]
pub struct FlattenedCutout {
    /// 来源切割轮廓的稳定标识。
    pub id: String,
    /// 来源参考面板标识。
    pub reference_panel: String,
    /// 最终展开坐标系中的二维闭合边界。
    pub boundary: Vec<[f32; 2]>,
}

pub(super) fn validate(
    cutouts: &[SheetMetalCutout],
    panels: &BTreeMap<&str, &SheetMetalPanel>,
) -> Result<(), SheetMetalUnfoldError> {
    let mut ids = BTreeMap::new();
    for cutout in cutouts {
        if cutout.id.is_empty() || ids.insert(cutout.id.as_str(), ()).is_some() {
            return Err(SheetMetalUnfoldError::DuplicateCutout);
        }
        if !panels.contains_key(cutout.reference_panel.as_str())
            || cutout.boundary.len() < 3
            || cutout.boundary.iter().any(|point| {
                !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite()
            })
        {
            return Err(SheetMetalUnfoldError::InvalidCutout);
        }
    }
    Ok(())
}
