//! 原真实保存模型：全局Edge连通仍为1但局部双fan，不能用两个分离小片冒充。
use super::*;
use crate::direct_body_source::{DirectBodyEraseBudget, erase_body_edges};
const EDGES: [&str; 4] = [
    "body_2ac5f6fc-62be-45ba-9d7d-24c5f0079f1c",
    "body_6ae7a341-a469-4f27-b7fa-e4ffdee1ac3c",
    "body_4ec3a06d-ca1f-4b12-a0e6-22c81c1d15c3",
    "body_93633f88-5a90-48b0-9579-b8946fb00185",
];
fn source() -> DirectBodySource {
    serde_json::from_str(include_str!("tests/saved_source.json")).unwrap()
}
fn before_organization(
    source: &DirectBodySource,
    edge: &str,
) -> (Plan, Trial, DirectBodySourceError) {
    let plan = super::super::super::plan::prepare(source, &[edge], Default::default()).unwrap();
    let mut trial = Trial {
        source: source.clone(),
        names: super::super::names::Names::new(source),
        modified: BTreeMap::new(),
        representatives: BTreeMap::new(),
        primary: Vec::new(),
    };
    super::super::faces::apply(source, &plan, &mut trial).unwrap();
    super::super::ownership::apply(source, &plan, &mut trial).unwrap();
    identity::native::retain(&mut trial.source).unwrap();
    let (topology, _) = crate::direct_body_source::decode::raw_tables(&trial.source).unwrap();
    let roots = crate::direct_body_source::roots::explicit_ownership(&topology, None).unwrap();
    trial.source.roots =
        Some(crate::direct_body_source::roots::stable(&trial.source, roots.roots()).unwrap());
    let error = trial.source.to_brep().unwrap_err();
    (plan, trial, error)
}
#[test]
fn actual_saved_single_edge_deletion_keeps_surface_geometry_and_promotes_true_face_roots() {
    let source = source();
    let frozen = source.clone();
    for edge in EDGES {
        let (plan, _, error) = before_organization(&source, edge);
        let DirectBodySourceError::TopologyValidation(report) = error else {
            panic!("必须保原真实首红类别")
        };
        assert!(
            report
                .issues
                .iter()
                .filter(|q| q.severity == Severity::Error)
                .all(|q| matches!(
                    q.kind,
                    Issue::NonManifoldVertex {
                        fans: 2,
                        boundary_edges: 4,
                        ..
                    }
                ))
        );
        assert_eq!(report.shells.len(), 1);
        assert_eq!(
            report.shells[0].connected_components, 1,
            "不是只测简单分离面"
        );
        assert!(
            !report.shells[0].manifold && report.shells[0].orientable && !report.shells[0].closed
        );
        let result = erase_body_edges(
            &source,
            &[edge],
            DirectBodyEraseBudget::default(),
            &mut || panic!("只改组织不造持久身份"),
        )
        .unwrap();
        assert_eq!(source, frozen);
        assert_eq!(result.removed_edges, vec![String::from(edge)]);
        assert!(result.source.shells.is_empty() && result.source.solids.is_empty());
        assert_eq!(result.source.faces.len(), 24);
        assert_eq!(result.source.edges.len(), 62);
        for old in source.edges.iter().filter(|e| e.id != edge) {
            assert_eq!(
                result.source.edges.iter().find(|e| e.id == old.id),
                Some(old)
            );
        }
        for vertex in &result.source.vertices {
            assert_eq!(
                source.vertices.iter().find(|v| v.id == vertex.id),
                Some(vertex)
            );
        }
        let invalid = plan
            .topology
            .invalid_faces
            .iter()
            .map(|f| source.faces[f.0].id.clone())
            .collect::<BTreeSet<_>>();
        for old in source.faces.iter().filter(|f| !invalid.contains(&f.id)) {
            assert_eq!(
                result.source.faces.iter().find(|f| f.id == old.id),
                Some(old)
            );
        }
        for old in source
            .planar_edge_parameters
            .iter()
            .flatten()
            .filter(|q| q.edge_id != edge)
        {
            assert!(
                result
                    .source
                    .planar_edge_parameters
                    .as_ref()
                    .unwrap()
                    .contains(old)
            );
        }
        let roots = result.source.roots.as_ref().unwrap();
        for face in &result.source.faces {
            assert!(roots.contains(&Ref {
                kind: Kind::Face,
                id: face.id.clone()
            }));
        }
        let old_shell = &source.shells[0].id;
        let evolution = result
            .evolution
            .modified
            .iter()
            .find(|m| {
                m.source
                    == Ref {
                        kind: Kind::Shell,
                        id: old_shell.clone(),
                    }
            })
            .unwrap();
        assert_eq!(evolution.results.len(), 24);
        assert!(
            evolution
                .results
                .iter()
                .all(|r| r.kind == Kind::Face && roots.contains(r))
        );
        for old in source
            .roots
            .iter()
            .flatten()
            .filter(|r| r.kind != Kind::Shell)
        {
            assert!(roots.contains(old));
        }
        assert_eq!(
            result.source.tolerance.to_bits(),
            source.tolerance.to_bits()
        );
        assert_eq!(result.source.version, source.version);
        result.source.to_brep().unwrap();
        let encoded = serde_json::to_vec(&result.source).unwrap();
        let reopened: DirectBodySource = serde_json::from_slice(&encoded).unwrap();
        assert_eq!(reopened, result.source);
        reopened.to_brep().unwrap();
    }
}
#[test]
fn closed_unaffected_shell_and_other_typed_error_cannot_authorize_surface_root_promotion() {
    let source = source();
    for mode in 0..4 {
        let (mut plan, mut trial, mut error) = before_organization(&source, EDGES[0]);
        match mode {
            0 => trial.source.shells[0].closed = true,
            1 => {
                plan.topology.invalid_faces.clear();
                plan.topology.merged_domains.clear();
            }
            2 => {
                if let DirectBodySourceError::TopologyValidation(report) = &mut error {
                    report.issues.push(rcmg_topo::ExactBRepValidationIssue {
                        entity: Entity::Model,
                        severity: Severity::Error,
                        kind: Issue::InvalidOptions,
                    });
                }
            }
            _ => error = DirectBodySourceError::InvalidNativeParameter("unrelated native error"),
        }
        let before = trial.source.clone();
        assert!(!retire_pinched_shells(&source, &plan, &mut trial, &error).unwrap());
        assert_eq!(trial.source, before);
    }
}
