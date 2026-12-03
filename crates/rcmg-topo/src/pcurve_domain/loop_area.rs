//! 公共参数环面积入口；旧近似返回与新精确离散边界见证共用一个内核。
use super::{ExactParameterLoop, PCurveDomainError, PCurveDomainOptions};
use rcmg_scalar::Expansion64;

impl ExactParameterLoop {
    /// 返回原f32近似面积；超出f32量级可为inf，极小面积可舍入到0。
    /// 新的判号/面积比较须使用signed_area_expansion，不能用估计值符号冒充证书。
    pub fn signed_area(&self, options: PCurveDomainOptions) -> Result<f32, PCurveDomainError> {
        self.signed_area_expansion(options)
            .map(|area| area.estimate() as f32)
    }
    /// 返回原细分边界的精确有向面积展开式；精确性指f32离散点多边形。
    ///
    /// pcurve细分仍使用原误差/深度策略，不宣称解析曲线积分或提高作者容差。
    /// 面积判号用Expansion64::sign，绝对值比较用原展开式差的sign；estimate仅诊断。
    pub fn signed_area_expansion(
        &self,
        options: PCurveDomainOptions,
    ) -> Result<Expansion64, PCurveDomainError> {
        if self.segments.is_empty() {
            return Err(PCurveDomainError::InvalidTopology);
        }
        super::loop_geometry::signed_area_expansion(&self.tessellate(options)?)
    }
}
