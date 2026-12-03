use alloc::{collections::BTreeSet, format, string::String, vec::Vec};

use crate::pmi::PmiSemantic;

use super::{
    Ap242ApplicationProtocol, Ap242LeaderLine, Ap242LeaderLineKind, Ap242PmiDiagnostic,
    Ap242PmiDiagnosticCode, Ap242PmiItem, Ap242PmiMode, Ap242PmiPackage, Ap242PmiPresentation,
    Ap242PmiValidation, Ap242SavedView, Ap242SavedViewCamera, Ap242ShapeAspectRole,
};

impl Ap242PmiPackage {
    /// 返回按稳定 ID 排序的条目引用，供 writer 确定性分配 STEP 实体号。
    pub fn sorted_items(&self) -> Vec<&Ap242PmiItem> {
        let mut items = self.items.iter().collect::<Vec<_>>();
        items.sort_by(|left, right| left.id.cmp(&right.id));
        items
    }

    /// 校验语义、形状关联、呈现和基准依赖。
    pub fn validate(&self) -> Ap242PmiValidation {
        let mut diagnostics = Vec::new();
        if self.product_id.trim().is_empty() {
            diagnostics.push(package_diagnostic(
                Ap242PmiDiagnosticCode::EmptyId,
                "AP242 产品 ID 不能为空",
            ));
        }
        if self.mode == Ap242PmiMode::SemanticAndPresentation
            && self.protocol != Ap242ApplicationProtocol::Edition3
        {
            diagnostics.push(package_diagnostic(
                Ap242PmiDiagnosticCode::IncompatibleProtocol,
                "AP242 PMI 占位呈现要求 Edition 3",
            ));
        }
        let mut ids = BTreeSet::new();
        let mut datums = BTreeSet::new();
        for item in &self.items {
            validate_item(item, self.mode, &mut ids, &mut datums, &mut diagnostics);
        }
        validate_saved_views(self, &ids, &mut diagnostics);
        for item in &self.items {
            if let PmiSemantic::GeometricTolerance(frame) = &item.semantic {
                for datum in &frame.datums {
                    if !datums.contains(&datum.identifier) {
                        diagnostics.push(item_diagnostic(
                            item,
                            Ap242PmiDiagnosticCode::MissingDatum,
                            format!("几何公差引用了未定义基准 {}", datum.identifier),
                        ));
                    }
                }
            }
        }
        Ap242PmiValidation {
            valid: diagnostics.is_empty(),
            diagnostics,
        }
    }
}

fn validate_saved_views(
    package: &Ap242PmiPackage,
    pmi_ids: &BTreeSet<String>,
    diagnostics: &mut Vec<Ap242PmiDiagnostic>,
) {
    if !package.saved_views.is_empty() && package.protocol == Ap242ApplicationProtocol::Edition1 {
        diagnostics.push(package_diagnostic(
            Ap242PmiDiagnosticCode::IncompatibleProtocol,
            "AP242 命名保存视图要求 Edition 2 或 Edition 3",
        ));
    }
    let mut view_ids = BTreeSet::new();
    let mut default_count = 0usize;
    for view in &package.saved_views {
        if view.id.trim().is_empty() {
            diagnostics.push(saved_view_diagnostic(
                view,
                Ap242PmiDiagnosticCode::EmptyId,
                "保存视图 ID 不能为空",
            ));
        } else if !view_ids.insert(view.id.clone()) {
            diagnostics.push(saved_view_diagnostic(
                view,
                Ap242PmiDiagnosticCode::DuplicateSavedView,
                "保存视图 ID 重复",
            ));
        }
        if view.name.trim().is_empty() || !saved_view_camera_is_valid(&view.camera) {
            diagnostics.push(saved_view_diagnostic(
                view,
                Ap242PmiDiagnosticCode::InvalidSavedView,
                "保存视图名称、相机坐标系、裁剪距离或视窗无效",
            ));
        }
        let mut visible = BTreeSet::new();
        for pmi_id in &view.visible_pmi_ids {
            if !visible.insert(pmi_id) || !pmi_ids.contains(pmi_id) {
                diagnostics.push(saved_view_diagnostic(
                    view,
                    Ap242PmiDiagnosticCode::MissingSavedViewItem,
                    format!("保存视图引用了重复或不存在的 PMI {pmi_id}"),
                ));
            }
        }
        default_count += usize::from(view.is_default);
    }
    if default_count > 1 {
        diagnostics.push(package_diagnostic(
            Ap242PmiDiagnosticCode::MultipleDefaultViews,
            "同一 AP242 产品最多只能定义一个默认保存视图",
        ));
    }
}

fn saved_view_camera_is_valid(value: &Ap242SavedViewCamera) -> bool {
    value
        .position
        .iter()
        .chain(value.view_direction.iter())
        .chain(value.horizontal_direction.iter())
        .chain(value.window_size.iter())
        .copied()
        .chain([
            value.view_plane_distance,
            value.front_plane_distance,
            value.back_plane_distance,
        ])
        .all(f64::is_finite)
        && squared_length(value.view_direction) > f64::EPSILON
        && squared_length(value.horizontal_direction) > f64::EPSILON
        && squared_cross(value.view_direction, value.horizontal_direction) > f64::EPSILON
        && value.view_plane_distance > 0.0
        && value.front_plane_distance >= 0.0
        && value.back_plane_distance >= 0.0
        && value.window_size.into_iter().all(|size| size > 0.0)
}

fn validate_item(
    item: &Ap242PmiItem,
    mode: Ap242PmiMode,
    ids: &mut BTreeSet<String>,
    datums: &mut BTreeSet<String>,
    diagnostics: &mut Vec<Ap242PmiDiagnostic>,
) {
    if item.id.trim().is_empty() {
        diagnostics.push(item_diagnostic(
            item,
            Ap242PmiDiagnosticCode::EmptyId,
            "PMI ID 不能为空",
        ));
    } else if !ids.insert(item.id.clone()) {
        diagnostics.push(item_diagnostic(
            item,
            Ap242PmiDiagnosticCode::DuplicateId,
            "PMI ID 重复",
        ));
    }
    let semantic = item.semantic.validate();
    for value in semantic.diagnostics {
        diagnostics.push(item_diagnostic(
            item,
            Ap242PmiDiagnosticCode::InvalidSemantic,
            value.message,
        ));
    }
    if !matches!(&item.semantic, PmiSemantic::Note(_)) && item.targets.is_empty() {
        diagnostics.push(item_diagnostic(
            item,
            Ap242PmiDiagnosticCode::MissingTarget,
            "非说明类 PMI 必须关联至少一个 shape aspect",
        ));
    }
    if item.targets.iter().any(|target| {
        target.source_id.trim().is_empty() || target.persistent_name.trim().is_empty()
    }) {
        diagnostics.push(item_diagnostic(
            item,
            Ap242PmiDiagnosticCode::InvalidTarget,
            "shape aspect 的来源 ID 和持久名称不能为空",
        ));
    }
    if mode == Ap242PmiMode::SemanticAndPresentation && item.presentation.is_none() {
        diagnostics.push(item_diagnostic(
            item,
            Ap242PmiDiagnosticCode::MissingPresentation,
            "语义与呈现模式要求每个 PMI 提供呈现",
        ));
    }
    if item
        .presentation
        .as_ref()
        .is_some_and(|value| !presentation_is_valid(value))
    {
        diagnostics.push(item_diagnostic(
            item,
            Ap242PmiDiagnosticCode::InvalidPresentation,
            "PMI 呈现坐标、方向或引线无效",
        ));
    }
    if let PmiSemantic::Datum(value) = &item.semantic
        && !datums.insert(value.identifier.clone())
    {
        diagnostics.push(item_diagnostic(
            item,
            Ap242PmiDiagnosticCode::DuplicateDatum,
            format!("基准标识 {} 重复", value.identifier),
        ));
    }
}

fn presentation_is_valid(value: &Ap242PmiPresentation) -> bool {
    let finite = value
        .origin
        .iter()
        .chain(value.normal.iter())
        .chain(value.text_direction.iter())
        .chain(
            value
                .leader_lines
                .iter()
                .flat_map(|line| line.points.iter().flat_map(|point| point.position.iter())),
        )
        .all(|coordinate| coordinate.is_finite());
    finite
        && value.line_spacing.is_finite()
        && value.line_spacing > 0.0
        && squared_length(value.normal) > f64::EPSILON
        && squared_length(value.text_direction) > f64::EPSILON
        && squared_cross(value.normal, value.text_direction) > f64::EPSILON
        && value
            .leader_lines
            .iter()
            .enumerate()
            .all(|(index, line)| leader_line_is_valid(index, line, &value.leader_lines))
}

fn leader_line_is_valid(index: usize, line: &Ap242LeaderLine, lines: &[Ap242LeaderLine]) -> bool {
    if line.points.len() < 2
        || line.points.iter().any(|point| {
            point.associated_surface.as_ref().is_some_and(|surface| {
                surface.role != Ap242ShapeAspectRole::Face
                    || surface.source_id.trim().is_empty()
                    || surface.persistent_name.trim().is_empty()
            })
        })
    {
        return false;
    }
    let start_has_surface = line
        .points
        .first()
        .is_some_and(|point| point.associated_surface.is_some());
    let end_has_surface = line
        .points
        .last()
        .is_some_and(|point| point.associated_surface.is_some());
    match line.kind {
        Ap242LeaderLineKind::AnnotationToModel => !start_has_surface && end_has_surface,
        Ap242LeaderLineKind::AnnotationToAnnotation => !start_has_surface && !end_has_surface,
        Ap242LeaderLineKind::Auxiliary { controlling_leader } => {
            !start_has_surface
                && end_has_surface
                && controlling_leader != index
                && lines.get(controlling_leader).is_some_and(|controller| {
                    controller.kind == Ap242LeaderLineKind::AnnotationToModel
                })
        }
    }
}

fn squared_length(value: [f64; 3]) -> f64 {
    value.into_iter().map(|item| item * item).sum()
}

fn squared_cross(left: [f64; 3], right: [f64; 3]) -> f64 {
    squared_length([
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ])
}

fn item_diagnostic(
    item: &Ap242PmiItem,
    code: Ap242PmiDiagnosticCode,
    message: impl Into<String>,
) -> Ap242PmiDiagnostic {
    Ap242PmiDiagnostic {
        item_id: Some(item.id.clone()),
        code,
        message: message.into(),
    }
}

fn package_diagnostic(
    code: Ap242PmiDiagnosticCode,
    message: impl Into<String>,
) -> Ap242PmiDiagnostic {
    Ap242PmiDiagnostic {
        item_id: None,
        code,
        message: message.into(),
    }
}

fn saved_view_diagnostic(
    view: &Ap242SavedView,
    code: Ap242PmiDiagnosticCode,
    message: impl Into<String>,
) -> Ap242PmiDiagnostic {
    Ap242PmiDiagnostic {
        item_id: Some(view.id.clone()),
        code,
        message: message.into(),
    }
}
