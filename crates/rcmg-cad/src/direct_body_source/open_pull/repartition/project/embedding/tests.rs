//! 原actual38首拒8源的冻结数值回归；不含项目/UI数据，也不冒作者整链验收。
use super::*;
use rcmg_topo::planar_arrangement::{
    PlanarArrangement, PlanarArrangementCache, PlanarArrangementOptions, PlanarCurveInput,
    PlanarDiagnosticCode, PlanarDiagnosticSeverity,
};
mod fixture;
use fixture::*;
type Ports = ([[f32; 2]; 2], [Key; 2]);
#[derive(Clone)]
struct Policy(BTreeMap<usize, Ports>);
impl PlanarConnectionPolicy<usize, ParametricCurve> for Policy {
    type EndpointKey = Key;
    const CERTIFIED_LINES: bool = true;
    fn max_ports(&self) -> usize {
        256
    }
    fn project_line(
        &self,
        id: &usize,
        _: &ParametricCurve,
    ) -> Result<PlanarLineInput<Key>, PlanarConnectionError> {
        let &(points, keys) = self.0.get(id).ok_or(PlanarConnectionError::Uncertified)?;
        Ok(PlanarLineInput {
            points,
            endpoint_keys: keys.map(Some),
        })
    }
}
fn xyz(bits: [u32; 3]) -> XYZ<f32> {
    let p = bits.map(f32::from_bits);
    XYZ::new(p[0], p[1], p[2])
}
fn pair(bits: [u32; 6]) -> [XYZ<f32>; 2] {
    [
        xyz([bits[0], bits[1], bits[2]]),
        xyz([bits[3], bits[4], bits[5]]),
    ]
}
fn graph(policy: Policy) -> PlanarArrangement<usize> {
    let inputs: Vec<_> = policy
        .0
        .iter()
        .map(|(&source_id, (uv, _))| PlanarCurveInput {
            source_id,
            curve: ParametricCurve::Line {
                start: XYZ::new(uv[0][0], uv[0][1], 0.),
                end: XYZ::new(uv[1][0], uv[1][1], 0.),
            },
        })
        .collect();
    PlanarArrangementCache::build_with_connections(
        inputs,
        PlanarArrangementOptions {
            tolerance: f32::from_bits(929907714),
            ..Default::default()
        },
        policy,
    )
    .arrangement()
    .clone()
}
fn captured(certified: bool) -> Policy {
    let axes = FRAME.map(xyz);
    let plane = PlaneSurface {
        origin: axes[0],
        u_axis: axes[1],
        v_axis: axes[2],
    };
    let coordinates = PlanarCoordinates::try_new(plane, 1e-5).unwrap();
    let embedding = Embedding::new(&coordinates, &axes, 1e-5).unwrap();
    let mut result = BTreeMap::new();
    let mut shared = BTreeMap::new();
    for i in 0..8 {
        let original = [[UV[i][0], UV[i][1]], [UV[i][2], UV[i][3]]].map(|p| p.map(f32::from_bits));
        let points = pair(WORLD[i]);
        let native = pair(SUPPORT[i]);
        let range = RANGE[i].map(f32::from_bits);
        let edge = BRepEdge::new(
            EdgeId(IDS[i]),
            VertexId(0),
            VertexId(1),
            CurveGeometry::Line {
                start: native[0],
                end: native[1],
            },
            (range[0], range[1]),
        );
        let declared = core::array::from_fn(|at| {
            matches!(KEYS[i][at], Key::Original(_)).then_some(original[at])
        });
        let uv = if certified {
            embedding.line(&edge, points, declared).unwrap()
        } else {
            original
        };
        for (key, point) in KEYS[i].into_iter().zip(uv) {
            if let Some(old) = shared.insert(key, point) {
                assert_eq!(old, point);
            }
        }
        result.insert(IDS[i], (uv, KEYS[i]));
    }
    Policy(result)
}
#[test]
fn actual_eight_sources_preserve_keys_and_native_but_remove_false_rn_collision() {
    let before = (UV, WORLD, SUPPORT, RANGE, KEYS);
    let old = graph(captured(false));
    assert!(
        old.diagnostics
            .iter()
            .any(|d| d.code == PlanarDiagnosticCode::UncertifiedInterval)
    );
    let current = graph(captured(true));
    assert_eq!(
        (
            current.nodes.len(),
            current.half_edges.len() / 2,
            current.faces.len()
        ),
        (6, 7, 2)
    );
    assert!(
        current
            .diagnostics
            .iter()
            .all(|d| d.code == PlanarDiagnosticCode::OpenComponent)
    );
    assert_eq!(before, (UV, WORLD, SUPPORT, RANGE, KEYS));
    // 不同Key在同UV出现仍由原公共图拒绝，绝不因为stored投影而焊接。
    let mut invalid = captured(true);
    invalid.0.get_mut(&64).unwrap().1[0] = Key::Tool(VertexId(900));
    assert!(
        graph(invalid)
            .diagnostics
            .iter()
            .any(|d| d.severity == PlanarDiagnosticSeverity::Error)
    );
}
#[test]
fn mirrored_skew_frame_and_descending_native_range_keep_direction() {
    let axes = [
        XYZ::new(4., -2., 1.),
        XYZ::new(-2., 0., 0.),
        XYZ::new(1., 3., 0.),
    ];
    let plane = PlaneSurface {
        origin: axes[0],
        u_axis: axes[1],
        v_axis: axes[2],
    };
    let coordinates = PlanarCoordinates::try_new(plane, 1e-5).unwrap();
    let embedding = Embedding::new(&coordinates, &axes, 1e-5).unwrap();
    let world = |uv: [f32; 2]| axes[0] + axes[1] * uv[0] + axes[2] * uv[1];
    let edge = BRepEdge::new(
        EdgeId(0),
        VertexId(0),
        VertexId(1),
        CurveGeometry::Line {
            start: world([0., 0.]),
            end: world([2., 1.]),
        },
        (1., 0.),
    );
    assert_eq!(
        embedding
            .line(
                &edge,
                [world([2., 1.]), world([0., 0.])],
                [Some([2., 1.]), Some([0., 0.])]
            )
            .unwrap(),
        [[2., 1.], [0., 0.]]
    );
    assert!(Embedding::new(&coordinates, &axes, 0.).is_err());
    let mut bad = edge.clone();
    bad.parameter_range = (1., 1.);
    assert!(
        embedding
            .line(&bad, [world([2., 1.]), world([0., 0.])], [None, None])
            .is_err()
    );
}
#[test]
fn world_length_budget_and_full_native_carrier_are_not_uv_epsilon() {
    let axes = [
        XYZ::new(0., 0., 0.),
        XYZ::new(1024., 0., 0.),
        XYZ::new(0., 1., 0.),
    ];
    let plane = PlaneSurface {
        origin: axes[0],
        u_axis: axes[1],
        v_axis: axes[2],
    };
    let coordinates = PlanarCoordinates::try_new(plane, 1e-5).unwrap();
    let embedding = Embedding::new(&coordinates, &axes, 1e-5).unwrap();
    let points = [XYZ::new(0., 0., 0.), XYZ::new(1024., 0., 0.)];
    let mut edge = BRepEdge::new(
        EdgeId(0),
        VertexId(0),
        VertexId(1),
        CurveGeometry::Line {
            start: points[0],
            end: points[1],
        },
        (0., 1.),
    );
    assert!(
        embedding
            .line(&edge, points, [Some([0., 0.]), Some([1., 0.])])
            .is_ok()
    );
    let uv_gap = 2f32.powi(-25); // UV小于tol，真实world偏差为2^-15，大于tol。
    assert!(uv_gap < 1e-5);
    assert!(
        embedding
            .line(&edge, points, [Some([uv_gap, 0.]), Some([1., 0.])])
            .is_err()
    );
    edge.curve = CurveGeometry::Line {
        start: XYZ::new(0., 2e-5, 0.),
        end: XYZ::new(1024., 2e-5, 0.),
    };
    assert!(embedding.line(&edge, points, [None, None]).is_err());
    assert!(
        embedding
            .line(&edge, [XYZ::new(f32::NAN, 0., 0.), points[1]], [None, None])
            .is_err()
    );
}

#[test]
fn original_vertex_zero_tolerance_still_requires_exact_native_equality() {
    use crate::direct_body_source::planar_lines::numeric::{scalar, support};
    let mut original = PinnedLine {
        point: XYZ::new(0., 0., 0.),
        tolerance: 0.,
    };
    let key = Some(Key::Original(VertexId(0)));
    assert_eq!(
        support(
            &original,
            0,
            scalar(0.),
            |_| Ok(0.),
            original.point,
            key,
            1e-5
        )
        .unwrap(),
        0.
    );
    original.point.x = 2f32.powi(-24);
    assert!(
        support(
            &original,
            0,
            scalar(0.),
            |_| Ok(0.),
            original.point,
            key,
            1e-5
        )
        .is_err()
    );
    original.tolerance = 1e-5;
    assert!(
        support(
            &original,
            0,
            scalar(0.),
            |_| Ok(0.),
            original.point,
            key,
            1e-5
        )
        .is_ok()
    );
}
