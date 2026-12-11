//! 同一误差受控边界上的有符号四面体积分。

use super::validation::{validate_closed_solid, validate_options};
use super::{ExactMassPropertiesError, ExactMassPropertiesOptions};
use rcmg_mesh::measurement::BoundaryMassProperties;
use rcmg_topo::{BRepTopology, TessellationOptions, tessellate_brep};

/// 对闭合 B-Rep 执行有符号四面体边界积分。
pub fn compute_exact_mass_properties(
    topology: &BRepTopology,
    options: ExactMassPropertiesOptions,
) -> Result<BoundaryMassProperties, ExactMassPropertiesError> {
    let _trace = crate::exact_boolean_trace::stage("mass-total");
    crate::exact_boolean_trace::data(format_args!(
        "mass-input faces={} chord_tolerance={} max_curve_depth={} volume_tolerance={}",
        topology.faces.len(),
        options.chord_tolerance,
        options.max_curve_depth,
        options.volume_tolerance,
    ));
    let validation_trace = crate::exact_boolean_trace::stage("mass-validation");
    validate_options(options)?;
    validate_closed_solid(topology)?;
    drop(validation_trace);
    let mesh = {
        let _trace = crate::exact_boolean_trace::stage("mass-tessellation");
        tessellate_brep(
            topology,
            TessellationOptions {
                chord_tolerance: options.chord_tolerance,
                max_curve_depth: options.max_curve_depth,
            },
        )
        .map_err(ExactMassPropertiesError::Tessellation)?
    };
    crate::exact_boolean_trace::data(format_args!(
        "mass-mesh vertices={} triangles={}",
        mesh.vertices.len(),
        mesh.triangles.len(),
    ));
    let _trace = crate::exact_boolean_trace::stage("mass-integration");
    rcmg_mesh::measurement::integrate_triangle_boundary(
        &mesh.vertices,
        &mesh.triangles,
        rcmg_mesh::measurement::MeshMeasureOptions {
            volume_tolerance: options.volume_tolerance,
            ..Default::default()
        },
    )
    .map_err(ExactMassPropertiesError::Integration)
}
