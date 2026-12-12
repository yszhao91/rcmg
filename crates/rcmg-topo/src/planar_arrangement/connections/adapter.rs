//! 仅有限Line数据适配；point/derivative逐分量原CAD求值，不实现求交或连接算法。
use crate::planar_arrangement::*;

#[derive(Clone, Debug)]
pub struct Line {
    pub points: [[f32; 2]; 2],
    pub keys: [Option<usize>; 2],
}
impl PlanarArrangementCurve for Line {
    fn parameter_range(&self) -> (f32, f32) {
        (0., 1.)
    }
    fn point(&self, t: f32) -> [f32; 2] {
        // evaluation.rs::point_at Line及jet.point的原表达式；无FMA/新插值。
        let t = t.clamp(0., 1.);
        core::array::from_fn(|i| self.points[0][i] * (1. - t) + self.points[1][i] * t)
    }
    fn derivative(&self, _: f32) -> [f32; 2] {
        core::array::from_fn(|i| self.points[1][i] - self.points[0][i])
    }
    fn intersections(
        &self,
        _: &Self,
        _: f32,
    ) -> Result<rcmg_curve::CurveIntersectionReport<f32>, rcmg_curve::CurveIntersectionError> {
        panic!("认证测试不得回原近似intersections")
    }
    fn overlaps(&self, _: &Self, _: f32) -> bool {
        panic!("认证测试不得回原tol overlaps")
    }
    fn interval_is_degenerate(&self, _: (f32, f32), _: f32) -> Option<bool> {
        panic!("认证正区间不得用原tol判退化")
    }
}
#[derive(Clone, Copy)]
pub struct Policy(pub usize);
impl PlanarConnectionPolicy<usize, Line> for Policy {
    type EndpointKey = usize;
    const CERTIFIED_LINES: bool = true;
    fn max_ports(&self) -> usize {
        self.0
    }
    fn project_line(
        &self,
        _: &usize,
        line: &Line,
    ) -> Result<PlanarLineInput<usize>, PlanarConnectionError> {
        Ok(PlanarLineInput {
            points: line.points,
            endpoint_keys: line.keys,
        })
    }
}
pub fn input(source_id: usize, points: [[f32; 2]; 2]) -> PlanarCurveInput<usize, Line> {
    PlanarCurveInput {
        source_id,
        curve: Line {
            points,
            keys: [None, None],
        },
    }
}
pub fn cache(
    inputs: Vec<PlanarCurveInput<usize, Line>>,
) -> PlanarArrangementCache<usize, Line, Policy> {
    PlanarArrangementCache::build_with_connections(inputs, Default::default(), Policy(100_000))
}
#[cfg(test)]
pub fn no_errors(graph: &PlanarArrangement<usize>) {
    assert!(
        graph
            .diagnostics
            .iter()
            .all(|d| d.severity != PlanarDiagnosticSeverity::Error),
        "{:?}",
        graph.diagnostics
    );
}
#[cfg(test)]
pub fn rejected(graph: &PlanarArrangement<usize>) {
    assert!(
        graph
            .diagnostics
            .iter()
            .any(|d| d.code == PlanarDiagnosticCode::UncertifiedInterval
                && d.severity == PlanarDiagnosticSeverity::Error),
        "{:?}",
        graph.diagnostics
    );
}
