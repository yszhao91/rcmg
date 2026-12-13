//! 同一B-Rep结果的显示/质量回执适配；不实现布尔、三角化或来源推断。
use super::modeling::snapshot::brep_feature_scene;
use crate::model::Scene;
use rcmg_cad::api::{analysis::measurement::*, kernel::boolean::ExactBrepBooleanResult};
use rcmg_topo::{BRepTopology, SurfaceGeometry};
use serde_json::{Value, json};

pub(super) fn operands<'a>(
    target: &BRepTopology,
    tools: impl IntoIterator<Item = &'a BRepTopology>,
) -> Result<Scene, String> {
    let mut scene = brep_feature_scene(target)?;
    for tool in tools {
        let mut extra = brep_feature_scene(tool)?;
        for line in &mut extra.lines {
            line.color = "#c65a26";
        }
        scene.lines.extend(extra.lines);
        scene.triangles.extend(extra.triangles);
    }
    Ok(scene)
}

pub(super) fn describe(result: &ExactBrepBooleanResult) -> Result<(Value, Scene), String> {
    let options = ExactMassPropertiesOptions::default();
    let mass = if result.topology.solids.is_empty() {
        None
    } else {
        Some(
            compute_exact_mass_properties(&result.topology, options)
                .map_err(|e| format!("Boolean mass: {e:?}"))?,
        )
    };
    let scene = brep_feature_scene(&result.topology)?;
    let t = &result.topology;
    let receipt = json!({"strategy":format!("{:?}",result.strategy),"solids":t.solids.len(),
  "shells":t.shells.len(),"faces":t.faces.len(),"edges":t.edges.len(),
  "volume_m3":mass.as_ref().map_or(0.,|m|m.volume),"audit_present":result.audit.is_some(),
  "mass_boundary_triangles":mass.as_ref().map_or(0,|m|m.triangle_count),
  "mass_chord_tolerance_m":options.chord_tolerance,"mass_max_curve_depth":options.max_curve_depth,
  "faces_with_holes":t.faces.iter().filter(|f|!f.inner_loops.is_empty()).count(),
  "inner_loops":t.faces.iter().map(|f|f.inner_loops.len()).sum::<usize>(),
  "cylindrical_faces":t.faces.iter().filter(|f|matches!(f.surface,SurfaceGeometry::Cylinder(_))).count(),
  "periodic_parameter_seams":scene.lines.iter().filter(|l|l.parameter_seam).count(),
  "face_sources":result.face_sources.iter().map(|sources|sources.iter().map(|s|json!({"operand":format!("{:?}",s.operand),"face":s.face.0})).collect::<Vec<_>>()).collect::<Vec<_>>(),
  "precision":"f32 B-Rep geometry; f64 boundary integration, not exact arithmetic"});
    Ok((receipt, scene))
}
