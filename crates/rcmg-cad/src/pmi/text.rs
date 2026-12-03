//! PMI 语义的确定性 Unicode 文本格式化。

use alloc::{format, string::String};

use super::{
    DimensionKind, DimensionSpecification, DimensionTolerance, GeometricCharacteristic,
    GeometricToleranceFrame, MaterialCondition, PmiSemantic, SurfaceLay,
    SurfaceTextureSpecification, ToleranceZoneShape, WeldContour, WeldSide, WeldSpecification,
    WeldType,
};

/// PMI 数值文本的稳定格式选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PmiTextFormatOptions {
    /// 小数位上限；尾随零始终移除。
    pub decimal_places: u8,
}

impl Default for PmiTextFormatOptions {
    fn default() -> Self {
        Self { decimal_places: 6 }
    }
}

/// STEP、工程图、UI 与检查计划共用的 PMI Unicode 格式化服务。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PmiTextFormatter {
    options: PmiTextFormatOptions,
}

impl Default for PmiTextFormatter {
    fn default() -> Self {
        Self::new(PmiTextFormatOptions::default())
    }
}

impl PmiTextFormatter {
    /// 使用显式稳定格式选项创建格式化器。
    pub const fn new(options: PmiTextFormatOptions) -> Self {
        Self { options }
    }

    /// 将语义对象格式化为不依赖显示载体的规范化 Unicode 字符串。
    pub fn format(&self, semantic: &PmiSemantic) -> String {
        match semantic {
            PmiSemantic::Dimension(value) => self.dimension(value),
            PmiSemantic::Datum(value) => value.identifier.clone(),
            PmiSemantic::GeometricTolerance(value) => self.geometric_tolerance(value),
            PmiSemantic::SurfaceTexture(value) => self.surface_texture(value),
            PmiSemantic::Weld(value) => self.weld(value),
            PmiSemantic::Note(value) => value.clone(),
        }
    }

    fn dimension(&self, dimension: &DimensionSpecification) -> String {
        let nominal = self.number(dimension.nominal);
        let mut result = match dimension.kind {
            DimensionKind::Linear | DimensionKind::Ordinate => nominal,
            DimensionKind::Angular => format!("{nominal}°"),
            DimensionKind::Radius => format!("R{nominal}"),
            DimensionKind::Diameter => format!("⌀{nominal}"),
        };
        match &dimension.tolerance {
            DimensionTolerance::None => {}
            DimensionTolerance::Symmetric { value } => {
                result.push_str(" ±");
                result.push_str(&self.number(value.abs()));
            }
            DimensionTolerance::Deviation { upper, lower } => {
                result.push(' ');
                result.push_str(&self.signed_number(*upper));
                result.push('/');
                result.push_str(&self.signed_number(*lower));
            }
            DimensionTolerance::Limits { upper, lower } => {
                result = format!("{}/{}", self.number(*upper), self.number(*lower));
            }
            DimensionTolerance::Fit { designation } => {
                result.push(' ');
                result.push_str(designation);
            }
        }
        result
    }

    fn geometric_tolerance(&self, frame: &GeometricToleranceFrame) -> String {
        let mut result = String::from(characteristic_symbol(frame.characteristic));
        result.push_str(" | ");
        result.push_str(zone_prefix(frame.zone_shape));
        result.push_str(&self.number(frame.tolerance));
        if let Some(condition) = frame.material_condition {
            result.push(' ');
            result.push_str(material_condition_symbol(condition));
        }
        for datum in &frame.datums {
            result.push_str(" | ");
            result.push_str(&datum.identifier);
            if let Some(condition) = datum.material_condition {
                result.push(' ');
                result.push_str(material_condition_symbol(condition));
            }
        }
        if let Some(height) = frame.projected_zone_height {
            result.push_str(" | Ⓟ");
            result.push_str(&self.number(height));
        }
        if frame.free_state {
            result.push_str(" | Ⓕ");
        }
        if frame.tangent_plane {
            result.push_str(" | Ⓣ");
        }
        if let Some(offset) = frame.unequal_profile_offset {
            result.push_str(" | Ⓤ");
            result.push_str(&self.number(offset));
        }
        result
    }

    fn surface_texture(&self, texture: &SurfaceTextureSpecification) -> String {
        let mut result = format!("Ra {}", self.number(texture.roughness_ra));
        append_number(&mut result, "Rz", texture.roughness_rz, self);
        append_number(&mut result, "sampling", texture.sampling_length, self);
        append_number(&mut result, "allowance", texture.machining_allowance, self);
        if let Some(required) = texture.material_removal_required {
            result.push_str(if required {
                "; material removal required"
            } else {
                "; material removal prohibited"
            });
        }
        if let Some(lay) = texture.lay {
            result.push_str("; lay ");
            result.push_str(surface_lay_name(lay));
        }
        if let Some(process) = &texture.process {
            result.push_str("; process ");
            result.push_str(process);
        }
        result
    }

    fn weld(&self, weld: &WeldSpecification) -> String {
        let mut result = String::from(weld_type_name(&weld.weld_type));
        result.push_str(" weld; side ");
        result.push_str(weld_side_name(weld.side));
        append_number(&mut result, "size", weld.size, self);
        append_number(&mut result, "length", weld.length, self);
        append_number(&mut result, "pitch", weld.pitch, self);
        if let Some(contour) = weld.contour {
            result.push_str("; contour ");
            result.push_str(weld_contour_name(contour));
        }
        if weld.all_around {
            result.push_str("; all around");
        }
        if weld.field_weld {
            result.push_str("; field weld");
        }
        if let Some(reference) = &weld.process_reference {
            result.push_str("; process ");
            result.push_str(reference);
        }
        result
    }

    fn signed_number(&self, value: f64) -> String {
        let sign = if value.is_sign_negative() { '-' } else { '+' };
        format!("{sign}{}", self.number(value.abs()))
    }

    fn number(&self, value: f64) -> String {
        let precision = usize::from(self.options.decimal_places.min(15));
        let mut result = format!("{value:.precision$}");
        if result.contains('.') {
            while result.ends_with('0') {
                result.pop();
            }
            if result.ends_with('.') {
                result.pop();
            }
        }
        if result == "-0" {
            result.clear();
            result.push('0');
        }
        result
    }
}

fn append_number(
    target: &mut String,
    label: &str,
    value: Option<f64>,
    formatter: &PmiTextFormatter,
) {
    if let Some(value) = value {
        target.push_str("; ");
        target.push_str(label);
        target.push(' ');
        target.push_str(&formatter.number(value));
    }
}

const fn characteristic_symbol(value: GeometricCharacteristic) -> &'static str {
    match value {
        GeometricCharacteristic::Straightness => "⏤",
        GeometricCharacteristic::Flatness => "⏥",
        GeometricCharacteristic::Circularity => "○",
        GeometricCharacteristic::Cylindricity => "⌭",
        GeometricCharacteristic::ProfileOfLine => "⌒",
        GeometricCharacteristic::ProfileOfSurface => "⌓",
        GeometricCharacteristic::Angularity => "∠",
        GeometricCharacteristic::Perpendicularity => "⟂",
        GeometricCharacteristic::Parallelism => "∥",
        GeometricCharacteristic::Position => "⌖",
        GeometricCharacteristic::Coaxiality => "◎",
        GeometricCharacteristic::Symmetry => "≡",
        GeometricCharacteristic::CircularRunout => "↗",
        GeometricCharacteristic::TotalRunout => "⇗",
    }
}

const fn zone_prefix(value: ToleranceZoneShape) -> &'static str {
    match value {
        ToleranceZoneShape::Width => "",
        ToleranceZoneShape::Diameter => "⌀",
        ToleranceZoneShape::SphericalDiameter => "S⌀",
    }
}

const fn material_condition_symbol(value: MaterialCondition) -> &'static str {
    match value {
        MaterialCondition::RegardlessOfFeatureSize => "Ⓢ",
        MaterialCondition::MaximumMaterialCondition => "Ⓜ",
        MaterialCondition::LeastMaterialCondition => "Ⓛ",
    }
}

const fn surface_lay_name(value: SurfaceLay) -> &'static str {
    match value {
        SurfaceLay::Parallel => "parallel",
        SurfaceLay::Perpendicular => "perpendicular",
        SurfaceLay::Crossed => "crossed",
        SurfaceLay::Multidirectional => "multidirectional",
        SurfaceLay::Circular => "circular",
        SurfaceLay::Radial => "radial",
        SurfaceLay::Particulate => "particulate",
    }
}

fn weld_type_name(value: &WeldType) -> &str {
    match value {
        WeldType::Fillet => "fillet",
        WeldType::SquareGroove => "square groove",
        WeldType::VGroove => "V groove",
        WeldType::BevelGroove => "bevel groove",
        WeldType::UGroove => "U groove",
        WeldType::JGroove => "J groove",
        WeldType::FlareV => "flare V",
        WeldType::FlareBevel => "flare bevel",
        WeldType::Plug => "plug",
        WeldType::Slot => "slot",
        WeldType::Spot => "spot",
        WeldType::Seam => "seam",
        WeldType::Stud => "stud",
        WeldType::Surfacing => "surfacing",
        WeldType::Other(name) => name,
    }
}

const fn weld_side_name(value: WeldSide) -> &'static str {
    match value {
        WeldSide::Arrow => "arrow",
        WeldSide::Other => "other",
        WeldSide::Both => "both",
    }
}

const fn weld_contour_name(value: WeldContour) -> &'static str {
    match value {
        WeldContour::Flush => "flush",
        WeldContour::Convex => "convex",
        WeldContour::Concave => "concave",
    }
}
