//! 借同一原工作拓扑的扫掠/重分割证书上下文，不持作者副本。
use super::*;
/// 一次提交借用同一不可变来源；ExactExtrude工具生成后补完有限扫掠证书。
pub(in crate::direct_body_source::open_pull) struct Context<'a> {
    pub(super) topology: &'a BRepTopology,
    pub(super) selected: FaceId,
    pub(super) tolerance: f32,
    pub(super) linear: (rcmg_core::XYZ<f32>, rcmg_core::XYZ<f32>),
}
impl Context<'_> {
    /// 仅提前拒绝组外阻挡；组内只是Frame候选，Ok不能替代最终完整Plan扫掠审核。
    pub(in crate::direct_body_source::open_pull) fn reject_unpartitioned_obstacles(
        &self,
        tool: &BRepTopology,
        distance: f32,
        groups: &crate::direct_body_source::open_pull::repartition::FaceGroups,
    ) -> Result<(), Error> {
        let (origin, normal) = self.linear;
        let direction = f64::from(distance.signum());
        finite_sweep::reject_unpartitioned_obstacles(
            self.topology,
            self.selected,
            tool,
            self.tolerance,
            |point| signed_distance(point, origin, normal) * direction,
            groups,
        )
    }

    pub(in crate::direct_body_source::open_pull) fn certify_repartition(
        &self,
        tool: &BRepTopology,
        distance: f32,
        plan: &crate::direct_body_source::open_pull::repartition::Plan,
    ) -> Result<(), Error> {
        let (origin, normal) = self.linear;
        let direction = f64::from(distance.signum());
        finite_sweep::certify_repartition(
            self.topology,
            self.selected,
            tool,
            self.tolerance,
            |point| signed_distance(point, origin, normal) * direction,
            plan,
        )
    }

    pub(in crate::direct_body_source::open_pull) fn certify_sweep(
        &self,
        tool: &BRepTopology,
        distance: f32,
    ) -> Result<(), Error> {
        let (origin, normal) = self.linear;
        // 距离已由原提交入口核实，normal已含Face sense；不翻作者或重造工具。
        let direction = f64::from(distance.signum());
        finite_sweep::certify(
            self.topology,
            self.selected,
            tool,
            self.tolerance,
            |point| signed_distance(point, origin, normal) * direction,
        )?;
        Ok(())
    }
}
