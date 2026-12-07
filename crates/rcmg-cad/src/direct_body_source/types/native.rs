//! v4声明式原生Plane参数关联；几何/拓扑仍只有原Source一份作者。
use super::*;
use crate::direct_body_source::DirectBodySourceError;
use serde::{Deserialize, Serialize};

/// 显式原生参数关联版本；旧版本读取和普通保存不自动升级。
pub const NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION: u32 = 4;
/// 单来源原生Plane支撑上限；支撑不是Face或可选Topo根。
pub const MAX_NATIVE_PLANE_SUPPORTS: usize = 4096;
/// 三张native关联表的合计行上限；调用者还须执行原完整Source总预算。
pub const MAX_NATIVE_PARAMETER_ENTRIES: usize = 100_000;

/// 同一来源内唯一的原生Plane支撑。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectBodyPlaneSupport {
    /// 原全局不复用ID命名空间中的支撑身份，不加入Topo可选Kind。
    pub id: String,
    /// 原始native参数框；不得归一化或按近共面复用。
    pub plane: DirectBodyPlane,
}

/// 一个真实Vertex在明确声明的Plane中的原生位置。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectBodyPlanarVertexParameter {
    /// 原真实Vertex稳定ID。
    pub vertex_id: String,
    /// 原生Plane支撑ID。
    pub plane_id: String,
    /// 原同一次排列节点UV，不由world逆投影猜测。
    pub uv: [f32; 2],
}

/// 一条真实边在声明Plane中的原参数关系；不复制world几何。
#[derive(Debug, Clone, PartialEq)]
pub struct DirectBodyPlanarEdgeParameter {
    /// 原真实Edge稳定ID。
    pub edge_id: String,
    /// 原生Plane支撑ID。
    pub plane_id: String,
    /// 首片仅Line；复用Face pcurve原数据类型，不创建假Face出现位置。
    pub geometry: DirectBodyPCurveGeometry,
    /// 原Edge native trim，逐值保持；Source仍服从原Topo升序门，不重置`[0,1]`。
    pub parameter_range: [f32; 2],
}

/// 已知Source版本对应的明确能力；未知版本不能当作更高功能的隐式超集。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectBodySourceCapabilities {
    /// 是否必须持久声明roots。
    pub explicit_roots: bool,
    /// 是否具有原Circle解析支撑表。
    pub analytic_curves: bool,
    /// 是否必须持久声明三张native关联表。
    pub native_parameters: bool,
}

/// 唯一版本能力分派；不使用`version >= 3`接受未知未来格式。
pub fn direct_body_source_version_capabilities(
    version: u32,
) -> Result<DirectBodySourceCapabilities, DirectBodySourceError> {
    let (explicit_roots, analytic_curves, native_parameters) = match version {
        LEGACY_DIRECT_BODY_SOURCE_VERSION => (false, false, false),
        DIRECT_BODY_SOURCE_VERSION => (true, false, false),
        ANALYTIC_DIRECT_BODY_SOURCE_VERSION => (true, true, false),
        NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION => (true, true, true),
        other => return Err(DirectBodySourceError::UnsupportedVersion(other)),
    };
    Ok(DirectBodySourceCapabilities {
        explicit_roots,
        analytic_curves,
        native_parameters,
    })
}
