//! AP242 命名保存视图与相机呈现。

use alloc::{format, vec::Vec};

use crate::exchange::{Ap242SavedView, Ap242SavedViewCamera, Ap242ViewProjection};
use crate::step_export::writer::{StepWriter, bool_value, escape, refs, step_number_f64};

use super::PresentationLink;

/// 保存视图验证属性所需的稳定 STEP 实体目录。
pub(super) struct SavedViewLink {
    pub(super) id: alloc::string::String,
    pub(super) draughting_model: i32,
    pub(super) model_geometric_view: i32,
}

/// 写入全部保存视图；全局模型始终作为 MDADR 的 `rep_2`。
pub(super) fn write_all(
    writer: &mut StepWriter,
    views: &[Ap242SavedView],
    links: &[PresentationLink],
    global_model: i32,
    product_shape: i32,
    representation_context: i32,
) -> Vec<SavedViewLink> {
    let mut ordered = views.iter().collect::<Vec<_>>();
    ordered.sort_by(|left, right| left.id.cmp(&right.id));
    ordered
        .into_iter()
        .map(|saved_view| {
            write_view(
                writer,
                saved_view,
                links,
                global_model,
                product_shape,
                representation_context,
            )
        })
        .collect()
}

fn write_view(
    writer: &mut StepWriter,
    saved_view: &Ap242SavedView,
    links: &[PresentationLink],
    global_model: i32,
    product_shape: i32,
    representation_context: i32,
) -> SavedViewLink {
    let camera = write_camera(writer, &saved_view.name, &saved_view.camera);
    let mut items = saved_view
        .visible_pmi_ids
        .iter()
        .filter_map(|id| links.iter().find(|link| link.id == *id))
        .map(|link| link.annotation_plane)
        .collect::<Vec<_>>();
    items.push(camera);

    let name = escape(&saved_view.name);
    let model = writer.add(format!(
        "(CHARACTERIZED_OBJECT(*,*)CHARACTERIZED_REPRESENTATION()DRAUGHTING_MODEL()REPRESENTATION('{name}',{},#{representation_context}))",
        refs(&items),
    ));
    let model_geometric_view = if saved_view.is_default {
        write_default_view(writer, &name, camera, model, product_shape)
    } else {
        writer.add(format!(
            "MODEL_GEOMETRIC_VIEW('{name}',$,#{camera},#{model})"
        ))
    };
    writer.add(format!(
        "MECHANICAL_DESIGN_AND_DRAUGHTING_RELATIONSHIP('saved view subset',$,#{model},#{global_model})"
    ));
    SavedViewLink {
        id: saved_view.id.clone(),
        draughting_model: model,
        model_geometric_view,
    }
}

fn write_camera(writer: &mut StepWriter, name: &str, camera: &Ap242SavedViewCamera) -> i32 {
    let origin = point(writer, camera.position);
    let view_direction = direction(writer, camera.view_direction);
    let horizontal_direction = direction(writer, camera.horizontal_direction);
    let reference_system = writer.add(format!(
        "AXIS2_PLACEMENT_3D('',#{origin},#{view_direction},#{horizontal_direction})"
    ));

    let [width, height] = camera.window_size;
    let window_origin = point(
        writer,
        [-0.5 * width, -0.5 * height, camera.view_plane_distance],
    );
    let window_placement = writer.add(format!("AXIS2_PLACEMENT_3D('',#{window_origin},$,$)"));
    let window = writer.add(format!(
        "PLANAR_BOX('',{},{},#{window_placement})",
        step_number_f64(width),
        step_number_f64(height),
    ));
    let projection_point = point(writer, [0.0, 0.0, 0.0]);
    let projection = match camera.projection {
        Ap242ViewProjection::Parallel => ".PARALLEL.",
        Ap242ViewProjection::Central => ".CENTRAL.",
    };
    let volume = writer.add(format!(
        "VIEW_VOLUME({projection},#{projection_point},{},{},{},{},{},{},#{window})",
        step_number_f64(camera.view_plane_distance),
        step_number_f64(camera.front_plane_distance),
        bool_value(false),
        step_number_f64(camera.back_plane_distance),
        bool_value(false),
        bool_value(true),
    ));
    writer.add(format!(
        "CAMERA_MODEL_D3('{}',#{reference_system},#{volume})",
        escape(name)
    ))
}

fn write_default_view(
    writer: &mut StepWriter,
    name: &str,
    camera: i32,
    model: i32,
    product_shape: i32,
) -> i32 {
    // Part 21 复合实例组件按词典序排列；product_definitional 是派生属性。
    writer.add(format!(
        "(CHARACTERIZED_ITEM_WITHIN_REPRESENTATION(#{camera},#{model})CHARACTERIZED_OBJECT('{name}',$)DEFAULT_MODEL_GEOMETRIC_VIEW()MODEL_GEOMETRIC_VIEW()SHAPE_ASPECT('{name}',$,#{product_shape},*))"
    ))
}

fn point(writer: &mut StepWriter, value: [f64; 3]) -> i32 {
    writer.add(format!(
        "CARTESIAN_POINT('',({},{},{}))",
        step_number_f64(value[0]),
        step_number_f64(value[1]),
        step_number_f64(value[2]),
    ))
}

fn direction(writer: &mut StepWriter, value: [f64; 3]) -> i32 {
    writer.add(format!(
        "DIRECTION('',({},{},{}))",
        step_number_f64(value[0]),
        step_number_f64(value[1]),
        step_number_f64(value[2]),
    ))
}
