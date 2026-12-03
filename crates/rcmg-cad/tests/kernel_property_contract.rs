//! 固定种子的跨域性质回归，失败样本必须保留为永久语料。

use rcmg_cad::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use rcmg_cad::exact_rigid_transform::{ExactRigidTransform, try_transform_brep_rigid};
use rcmg_cad::{ExactSolidAuditOptions, audit_exact_solid};
use rcmg_core::XYZ;
use rcmg_surface::{RationalTriangularBezierSurface, TriangularSurfaceProjectionOptions};

const SAMPLE_COUNT: usize = 256;

/// 跨平台确定性序列，保证失败样本可复现且无需额外随机依赖。
struct FixedSequence(u64);

impl FixedSequence {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn unit(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 40) as u32) as f32 / ((1_u32 << 24) - 1) as f32
    }

    fn signed(&mut self, scale: f32) -> f32 {
        (self.unit() * 2.0 - 1.0) * scale
    }

    fn point(&mut self, scale: f32) -> XYZ<f32> {
        XYZ::new(self.signed(scale), self.signed(scale), self.signed(scale))
    }
}

fn relative_close(actual: XYZ<f32>, expected: XYZ<f32>, scale: f32) {
    let tolerance = 2.0e-4 * scale.max(expected.length()).max(1.0);
    assert!(
        (actual - expected).length() <= tolerance,
        "actual={actual:?}, expected={expected:?}, tolerance={tolerance}"
    );
}

fn random_transform(sequence: &mut FixedSequence) -> ExactRigidTransform {
    let mut axis = sequence.point(1.0);
    if axis.length_squared() < 1.0e-6 {
        axis = XYZ::new(0.0, 0.0, 1.0);
    }
    axis = axis.normalize();
    let half_angle = sequence.signed(core::f32::consts::PI);
    let (sin, cos) = half_angle.sin_cos();
    ExactRigidTransform::new(
        sequence.point(10_000.0),
        [axis.x * sin, axis.y * sin, axis.z * sin, cos],
    )
    .expect("有限单位四元数必须形成刚体变换")
}

#[test]
fn rigid_transform_inverse_and_composition_hold_for_fixed_seed_corpus() {
    let mut sequence = FixedSequence::new(0x584f_522d_5249_4749);
    for _ in 0..SAMPLE_COUNT {
        let transform = random_transform(&mut sequence);
        let inverse = transform.inverse();
        let point = sequence.point(100_000.0);
        let vector = sequence.point(100.0);
        relative_close(inverse.point(transform.point(point)), point, 100_000.0);
        relative_close(inverse.vector(transform.vector(vector)), vector, 100.0);
        relative_close(transform.compose(inverse).point(point), point, 100_000.0);
    }
}

#[test]
fn triangular_surface_projection_recovers_random_interior_parameters() {
    let origin = XYZ::new(13.0, -7.0, 21.0);
    let u_axis = XYZ::new(1.0, 2.0, 3.0).normalize();
    let v_axis = XYZ::new(-2.0, 1.0, 0.0).normalize();
    let surface = RationalTriangularBezierSurface::polynomial(
        1,
        vec![origin, origin + v_axis * 8.0, origin + u_axis * 11.0],
    )
    .expect("一次三角曲面必须有效");
    let mut sequence = FixedSequence::new(0x584f_522d_5355_5246);

    for sample in 0..SAMPLE_COUNT {
        let u = 0.025 + sequence.unit() * 0.90;
        let v = 0.025 + sequence.unit() * (0.95 - u);
        let jet = surface.evaluate_jet(u, v).expect("内部参数必须可求值");
        let distance = 0.1 + sequence.unit() * 100.0;
        let projection = surface
            .project_point(
                jet.point + jet.normal * distance,
                TriangularSurfaceProjectionOptions::default(),
            )
            .expect("法向偏移点必须可投影");
        assert!(
            projection.converged,
            "sample={sample}, u={u}, v={v}, distance={distance}, projection={projection:#?}"
        );
        assert!((projection.parameters[0] - u).abs() <= 2.0e-4);
        assert!((projection.parameters[1] - v).abs() <= 2.0e-4);
        relative_close(projection.point, jet.point, 1.0);
    }
}

#[test]
fn exact_solid_audit_is_rigid_transform_invariant_for_fixed_seed_corpus() {
    let mut sequence = FixedSequence::new(0x584f_522d_4252_4550);
    for sample in 0..8 {
        let dimensions = [
            0.1 + sequence.unit() * 100.0,
            0.1 + sequence.unit() * 100.0,
            0.1 + sequence.unit() * 100.0,
        ];
        let frame = ExactPrimitiveFrame::from_xy(
            sequence.point(1_000.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        )
        .expect("正交坐标架必须有效");
        let source =
            ExactPrimitiveFactory::cuboid(frame, dimensions, ExactPrimitiveOptions::default())
                .expect("正尺寸长方体必须可构造");
        let source_report = audit_exact_solid(&source, ExactSolidAuditOptions::default());
        assert!(source_report.is_valid(), "源实体无效: {source_report:#?}");
        let transformed =
            try_transform_brep_rigid(&source, random_transform(&mut sequence), 1.0e-5)
                .expect("有效实体必须可执行刚体变换");
        let report = audit_exact_solid(&transformed, ExactSolidAuditOptions::default());
        assert!(report.is_valid(), "刚体变换破坏实体不变量: {report:#?}");
        let expected_volume = source_report.mass_properties.unwrap().volume;
        let actual_volume = report.mass_properties.unwrap().volume;
        let relative_error = (actual_volume - expected_volume).abs() / expected_volume.max(1.0);
        assert!(
            relative_error <= 2.0e-4,
            "sample={sample}, dimensions={dimensions:?}, expected_volume={expected_volume}, actual_volume={actual_volume}, relative_error={relative_error}"
        );
    }
}
