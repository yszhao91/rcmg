//! 纵边证明的独立解析控：native参数3/8，skew/镜像Frame、真短边不设世界epsilon。
use super::*;
#[test]
fn native_trim_for_dyadic_skew_short_carriers_uses_the_original_rounder() {
    for scale in [1., 2f32.powi(-20)] {
        for v in [XYZ::new(1., 0., 2.), XYZ::new(-1., 0., -2.)] {
            let mut source = super::super::tests::source();
            source.tolerance = 1e-5;
            let mut decoded = source.to_brep().unwrap();
            decoded.topology = BRepTopology::new();
            let p = |x, z| XYZ::new(x * scale, 0., z * scale);
            let a = decoded.topology.add_vertex(p(0., 0.));
            let b = decoded.topology.add_vertex(p(0., 1.));
            let old = decoded.topology.add_edge(
                a,
                b,
                CurveGeometry::Line {
                    start: p(0., 0.),
                    end: p(0., 4.),
                },
                (0., 0.25),
            );
            let mut tool = BRepTopology::new();
            let base = tool.add_vertex(p(0., 1.));
            let top = tool.add_vertex(p(0., 1.5));
            let next = tool.add_vertex(p(1., 1.5));
            let vertical = tool.add_edge(
                base,
                top,
                CurveGeometry::Line {
                    start: p(0., 1.),
                    end: p(0., 1.5),
                },
                (0., 1.),
            );
            let cap = tool.add_edge(
                top,
                next,
                CurveGeometry::Line {
                    start: p(0., 1.5),
                    end: p(1., 1.5),
                },
                (0., 1.),
            );
            for vertex in &mut tool.vertices {
                vertex.tolerance = source.tolerance;
            }
            let row = crate::ExtrudedEdgeProvenance {
                source_name: "carrier".into(),
                base_start_vertex: base,
                top_start_vertex: top,
                base_edge: cap,
                top_edge: cap,
                vertical_start_edge: Some(vertical),
                side_loop: LoopId(0),
                side_face: FaceId(0),
            };
            let extruded = crate::ExactExtrudeResult {
                topology: tool,
                edges: vec![row],
                loops: Vec::new(),
                regions: Vec::new(),
            };
            // 真实PreparedFace只提供无关借用，carrier不读取其profile或仿造输入图。
            let seed = super::super::tests::source();
            let d = seed.to_brep().unwrap();
            let face = FaceId(d.index[super::super::tests::CAP].index);
            let prepared =
                profile::from_face::<rcmg_mesh::CertifiedF32Boundary>(&seed, &d.topology, face)
                    .unwrap();
            let request = Request {
                source: &source,
                decoded: &decoded,
                prepared: &prepared,
                extruded: &extruded,
                selected: FaceId(0),
                protected: &[],
            };
            let data = project::Inputs {
                decoded: &decoded,
                tool: &extruded.topology,
                base: BTreeMap::from([(base, b)]),
            };
            let plane = PlaneSurface {
                origin: p(0., 0.),
                u_axis: XYZ::new(2., 0., 0.),
                v_axis: v,
            };
            assert_eq!(
                parameter(&request, &data, old, &extruded.edges[0], plane)
                    .unwrap()
                    .map(f32::to_bits),
                Some(0.375f32.to_bits())
            );
            // 非共线Line支撑是几何折痕，不能借世界tol吞掉，纵边不规整。
            let mut bent = extruded.clone();
            if let CurveGeometry::Line { end, .. } = &mut bent.topology.edges[vertical.0].curve {
                end.x = scale * 0.125;
            }
            let request = Request {
                extruded: &bent,
                ..request
            };
            let data = project::Inputs {
                tool: &bent.topology,
                ..data
            };
            assert_eq!(
                parameter(&request, &data, old, &bent.edges[0], plane).unwrap(),
                None
            );
        }
    }
}
