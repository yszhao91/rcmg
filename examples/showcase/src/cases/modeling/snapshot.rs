use crate::model::{Frame, Output, Scene, line, xyz};
use rcmg_cad::api::{analysis::measurement::*, modeling::direct::*};
use rcmg_topo::{EdgeId, FaceId, TessellationOptions, tessellate_brep, tessellate_edge};
use serde_json::{Value, json};

pub fn allocator() -> impl FnMut() -> String {
    let mut id = 0;
    move || {
        id += 1;
        format!("example-{id}")
    }
}
pub fn plane(origin: [f32; 3]) -> DirectBodyPlane {
    DirectBodyPlane {
        origin,
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    }
}
pub fn face(
    origin: [f32; 3],
    s: f32,
    a: &mut impl FnMut() -> String,
) -> Result<DirectBodySource, String> {
    create_planar_face(
        PlanarFaceRequest {
            plane: plane(origin),
            outer: &[[0., 0.], [s, 0.], [s, s], [0., s]],
            holes: &[],
            tolerance: 1e-5,
        },
        a,
    )
    .map_err(|e| format!("Create face: {e:?}"))
}
pub fn frame(source: &DirectBodySource, title: &str, operation: Value) -> Result<Frame, String> {
    let decoded = source
        .to_brep()
        .map_err(|e| format!("Decode direct source: {e:?}"))?;
    let topology = &decoded.topology;
    let scene = brep_scene(topology)?;
    let areas = (0..topology.faces.len())
        .map(|i| {
            measure_face_area(topology, FaceId(i), ExactFaceAreaOptions::default())
                .map_err(|e| format!("Measure face: {e:?}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Frame {
        title: title.into(),
        summary: json!({"vertices":source.vertices.len(),"edges":source.edges.len(),"faces":source.faces.len(),"shells":source.shells.len(),"solids":source.solids.len(),"areas_m2":areas,"area_m2":areas.iter().sum::<f64>(),"vertex_ids":source.vertices.iter().map(|v|&v.id).collect::<Vec<_>>(),"edge_ids":source.edges.iter().map(|e|&e.id).collect::<Vec<_>>(),"face_ids":source.faces.iter().map(|f|&f.id).collect::<Vec<_>>(),"solid_ids":source.solids.iter().map(|s|&s.id).collect::<Vec<_>>(),"operation":operation}),
        scene,
    })
}
/// 仅提取原拓扑的派生显示数据；精确布尔例子不伪造直接作者身份。
pub fn brep_scene(topology: &rcmg_topo::BRepTopology) -> Result<Scene, String> {
    snapshot(topology, false, TessellationOptions::default())
}
/// 布尔消费者显示外形棱线，同时保留全部原始拓扑边供诊断；显式作者分割仍用brep_scene。
pub fn brep_feature_scene(topology: &rcmg_topo::BRepTopology) -> Result<Scene, String> {
    snapshot(topology, true, TessellationOptions::default())
}
/// 约 400 像素高的工程装配预览，曲面显示弦高目标为墩高的 1/1000。
/// 保留三维精确实体、工程量积分和边界线的原始精度。
pub fn pier_scene(topology: &rcmg_topo::BRepTopology, h: f32) -> Result<Scene, String> {
    let mut scene = snapshot(
        topology,
        true,
        TessellationOptions {
            chord_tolerance: h / 1000.,
            ..Default::default()
        },
    )?;
    // 此入口只消费 RoundLoft 的圆端墩身。两封盖的边都是棱线，六个相切
    // 侧片的公共母线只用于检查放样。用原始环区分，不按采样位置猜测。
    let mut rim = vec![false; topology.edges.len()];
    for face in &topology.faces {
        if matches!(face.surface, rcmg_topo::SurfaceGeometry::Plane(_)) {
            for edge in &topology.loops[face.outer_loop.0].edges {
                rim[edge.edge_id.0] = true;
            }
        }
    }
    if rim.len() == 18 && rim.iter().filter(|&&v| v).count() == 12 {
        for (line, edge) in scene.lines.iter_mut().zip(rim) {
            line.tangent_join = !edge;
        }
    }
    Ok(scene)
}
fn snapshot(
    topology: &rcmg_topo::BRepTopology,
    classify_partitions: bool,
    surface_options: TessellationOptions,
) -> Result<Scene, String> {
    let options = TessellationOptions::default();
    let partitions = classify_partitions.then(|| topology.planar_partition_edges());
    let seams = classify_partitions.then(|| topology.periodic_seam_edges());
    let mesh =
        tessellate_brep(topology, surface_options).map_err(|e| format!("BRep display: {e:?}"))?;
    let triangles = mesh
        .triangles
        .iter()
        .map(|t| t.map(|i| xyz(mesh.vertices[i])))
        .collect();
    let lines = (0..topology.edges.len())
        .map(|i| {
            tessellate_edge(topology, EdgeId(i), options)
                .map(|p| {
                    let mut path = line(p.into_iter().map(xyz).collect(), "#285ed0");
                    path.surface_partition = partitions.as_ref().is_some_and(|mask| mask[i]);
                    path.parameter_seam = seams.as_ref().is_some_and(|mask| mask[i]);
                    path
                })
                .map_err(|e| format!("BRep edge display: {e:?}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Scene {
        dimension: 3,
        lines,
        triangles,
        labels: vec![],
    })
}
pub fn output(frames: Vec<Frame>) -> Result<Output, String> {
    let last = frames.last().ok_or("Modeling scenario has no frames")?;
    Ok(Output {
        summary: json!({"steps":frames.len(),"final":last.summary,"scope":"Native direct-body snapshots, stable IDs and true topology edges. Separate scene definitions interact only through an explicit scoped operation; not App mouse/UI acceptance."}),
        scene: last.scene.clone(),
        frames,
    })
}
