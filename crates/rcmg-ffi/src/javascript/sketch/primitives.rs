//! 线、圆和尺寸实体映射。
use super::*;

pub(super) fn angle_branch(value: &str) -> Result<AngleBranch, JsValue> {
    match value {
        "minor" => Ok(AngleBranch::Minor),
        "reflex" => Ok(AngleBranch::Reflex),
        "cw" => Ok(AngleBranch::Clockwise),
        "ccw" => Ok(AngleBranch::CounterClockwise),
        _ => Err(error("InvalidAngleBranch")),
    }
}
#[wasm_bindgen]
impl ConstraintSketch {
    /// X 向距离 m。
    #[wasm_bindgen(js_name=distanceX)]
    pub fn distance_x(
        &mut self,
        entity_a: usize,
        entity_b: usize,
        distance_m: f32,
    ) -> Result<usize, JsValue> {
        self.add(C::DistanceX {
            entity_a: Id(entity_a),
            entity_b: Id(entity_b),
            distance: distance_m,
        })
    }
    /// Y 向距离 m。
    #[wasm_bindgen(js_name=distanceY)]
    pub fn distance_y(
        &mut self,
        entity_a: usize,
        entity_b: usize,
        distance_m: f32,
    ) -> Result<usize, JsValue> {
        self.add(C::DistanceY {
            entity_a: Id(entity_a),
            entity_b: Id(entity_b),
            distance: distance_m,
        })
    }
    /// Z 向距离 m。
    #[wasm_bindgen(js_name=distanceZ)]
    pub fn distance_z(
        &mut self,
        entity_a: usize,
        entity_b: usize,
        distance_m: f32,
    ) -> Result<usize, JsValue> {
        self.add(C::DistanceZ {
            entity_a: Id(entity_a),
            entity_b: Id(entity_b),
            distance: distance_m,
        })
    }
    /// 两线夹角 rad，branch 取 minor/reflex/cw/ccw。
    #[wasm_bindgen(js_name=angle)]
    pub fn angle(
        &mut self,
        line_a: usize,
        line_b: usize,
        angle_rad: f32,
        branch: &str,
        plane_normal: &[f32],
    ) -> Result<usize, JsValue> {
        self.add(C::Angle {
            line_a: Id(line_a),
            line_b: Id(line_b),
            angle: angle_rad,
            branch: primitives::angle_branch(branch)?,
            plane_normal: entities::vector(plane_normal)?,
        })
    }
    /// 直线平行。
    #[wasm_bindgen(js_name=parallel)]
    pub fn parallel(&mut self, line_a: usize, line_b: usize) -> Result<usize, JsValue> {
        self.add(C::Parallel {
            line_a: Id(line_a),
            line_b: Id(line_b),
        })
    }
    /// 直线垂直。
    #[wasm_bindgen(js_name=perpendicular)]
    pub fn perpendicular(&mut self, line_a: usize, line_b: usize) -> Result<usize, JsValue> {
        self.add(C::Perpendicular {
            line_a: Id(line_a),
            line_b: Id(line_b),
        })
    }
    /// 实体相切，可指定接触点。
    #[wasm_bindgen(js_name=tangent)]
    pub fn tangent(
        &mut self,
        curve_a: usize,
        curve_b: usize,
        point: Option<usize>,
    ) -> Result<usize, JsValue> {
        self.add(C::Tangent {
            curve_a: Id(curve_a),
            curve_b: Id(curve_b),
            point: point.map(Id),
        })
    }
    /// 圆实体内切或外切。
    #[wasm_bindgen(js_name=entityCircleTangent)]
    pub fn entity_circle_tangent(
        &mut self,
        circle_a: usize,
        circle_b: usize,
        internal: bool,
    ) -> Result<usize, JsValue> {
        self.add(C::CircleTangent {
            circle_a: Id(circle_a),
            circle_b: Id(circle_b),
            mode: if internal {
                TangentMode::Internal
            } else {
                TangentMode::External
            },
        })
    }
    /// 直线水平。
    #[wasm_bindgen(js_name=lineHorizontal)]
    pub fn line_horizontal(&mut self, line: usize) -> Result<usize, JsValue> {
        self.add(C::Horizontal { line: Id(line) })
    }
    /// 直线竖直。
    #[wasm_bindgen(js_name=lineVertical)]
    pub fn line_vertical(&mut self, line: usize) -> Result<usize, JsValue> {
        self.add(C::Vertical { line: Id(line) })
    }
    /// 关于直线对称。
    #[wasm_bindgen(js_name=symmetric)]
    pub fn symmetric(
        &mut self,
        entity_a: usize,
        entity_b: usize,
        axis: usize,
    ) -> Result<usize, JsValue> {
        self.add(C::Symmetric {
            entity_a: Id(entity_a),
            entity_b: Id(entity_b),
            axis: Id(axis),
        })
    }
    /// 两直线等长。
    #[wasm_bindgen(js_name=equalLength)]
    pub fn equal_length(&mut self, line_a: usize, line_b: usize) -> Result<usize, JsValue> {
        self.add(C::EqualLength {
            line_a: Id(line_a),
            line_b: Id(line_b),
        })
    }
    /// 两圆等半径。
    #[wasm_bindgen(js_name=equalRadius)]
    pub fn equal_radius(&mut self, circle_a: usize, circle_b: usize) -> Result<usize, JsValue> {
        self.add(C::EqualRadius {
            circle_a: Id(circle_a),
            circle_b: Id(circle_b),
        })
    }
    /// 半径 m。
    #[wasm_bindgen(js_name=radius)]
    pub fn radius(&mut self, circle: usize, radius_m: f32) -> Result<usize, JsValue> {
        self.add(C::Radius {
            circle: Id(circle),
            radius: radius_m,
        })
    }
    /// 直径 m。
    #[wasm_bindgen(js_name=diameter)]
    pub fn diameter(&mut self, circle: usize, diameter_m: f32) -> Result<usize, JsValue> {
        self.add(C::Diameter {
            circle: Id(circle),
            diameter: diameter_m,
        })
    }
    /// 角度式圆弧的弧长 m。
    #[wasm_bindgen(js_name=entityArcLength)]
    pub fn entity_arc_length(&mut self, arc: usize, length_m: f32) -> Result<usize, JsValue> {
        self.add(C::ArcLength {
            arc: Id(arc),
            length: length_m,
        })
    }
    /// 圆心重合。
    #[wasm_bindgen(js_name=concentric)]
    pub fn concentric(&mut self, circle_a: usize, circle_b: usize) -> Result<usize, JsValue> {
        self.add(C::Concentric {
            circle_a: Id(circle_a),
            circle_b: Id(circle_b),
        })
    }
}
