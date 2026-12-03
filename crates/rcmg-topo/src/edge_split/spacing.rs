//! 仅选择批切的几何间距语义；不生成来源/求交/端口身份的证书。
mod sealed {
    pub trait Sealed {}
}

/// 封闭的静态间距策略；残差、原生参数、预算及原子发布仍只有原批切核。
/// 调用方必须先取得来源和共同端口证书，不能仅凭此策略声明切点相交。
pub trait EdgeSplitSpacingPolicy: sealed::Sealed {
    /// 是否仅允许原Line、按严格非零判存储间距；不会把残差容差设为零。
    const CERTIFIED_LINE: bool;
}

/// 旧入口的间距合同：原边首尾、cut到端点及相邻cut均须严格大于原容差。
#[derive(Debug, Clone, Copy, Default)]
pub struct ToleranceSpacing;
impl sealed::Sealed for ToleranceSpacing {}
impl EdgeSplitSpacingPolicy for ToleranceSpacing {
    const CERTIFIED_LINE: bool = false;
}

/// 已获证Line切点的间距合同：实际浮点点须严格不同，仍保原非零残差预算。
/// 公共核拒绝Arc/NURBS等其它曲线；不放宽原生域<=2ULP的既有范围门。
#[derive(Debug, Clone, Copy, Default)]
pub struct CertifiedLineSpacing;
impl sealed::Sealed for CertifiedLineSpacing {}
impl EdgeSplitSpacingPolicy for CertifiedLineSpacing {
    const CERTIFIED_LINE: bool = true;
}
