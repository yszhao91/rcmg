//! 平面几何和尺寸关系映射，各方法返回原生约束的稳定索引。
use super::*;

#[wasm_bindgen]
impl ConstraintSketch {
    /// 点间距离，单位 m。返回约束全局索引，可用作长度编辑句柄。
    pub fn distance(&mut self, a: usize, b: usize, distance_m: f32) -> Result<usize, JsValue> {
        self.add(C::Distance {
            entity_a: Id(a),
            entity_b: Id(b),
            distance: distance_m,
        })
    }
    /// 两点水平。
    pub fn horizontal(&mut self, a: usize, b: usize) -> Result<usize, JsValue> {
        self.add(C::HorizontalPoints {
            point_a: Id(a),
            point_b: Id(b),
        })
    }
    /// 两点竖直。
    pub fn vertical(&mut self, a: usize, b: usize) -> Result<usize, JsValue> {
        self.add(C::VerticalPoints {
            point_a: Id(a),
            point_b: Id(b),
        })
    }
    /// 点重合。
    pub fn coincident(&mut self, a: usize, b: usize) -> Result<usize, JsValue> {
        self.add(C::Coincident {
            point_a: Id(a),
            point_b: Id(b),
        })
    }
    /// 直线段中点。
    pub fn midpoint(&mut self, p: usize, a: usize, b: usize) -> Result<usize, JsValue> {
        self.add(C::MidpointPoints {
            point: Id(p),
            start: Id(a),
            end: Id(b),
        })
    }

    /// AB = 比例 × CD + 偏移 m。比例为正。
    #[wasm_bindgen(js_name=lengthRelation)]
    pub fn length_relation(
        &mut self,
        a: usize,
        b: usize,
        c: usize,
        d: usize,
        ratio: f32,
        offset_m: f32,
    ) -> Result<usize, JsValue> {
        self.add(C::DistanceRelationPoints {
            entity_a: Id(a),
            entity_b: Id(b),
            entity_c: Id(c),
            entity_d: Id(d),
            ratio,
            offset_m,
        })
    }
    /// 定义弧端等半径关系。相同圆心与端点可继续添加弓高、弧长或扫角。
    #[wasm_bindgen(js_name=arcRadii)]
    pub fn arc_radii(&mut self, center: usize, start: usize, end: usize) -> Result<usize, JsValue> {
        self.add(C::PointOnCirclePoints {
            center: Id(center),
            rim: Id(start),
            point: Id(end),
        })
    }
    /// 有向弓高 m，沿 +Z 观察。
    #[wasm_bindgen(js_name=arcSagitta)]
    pub fn arc_sagitta(
        &mut self,
        center: usize,
        start: usize,
        end: usize,
        clockwise: bool,
        sagitta_m: f32,
    ) -> Result<usize, JsValue> {
        self.add(C::ArcSagittaPoints {
            center: Id(center),
            start: Id(start),
            end: Id(end),
            branch: branch(clockwise),
            sagitta_m,
            plane_normal: XYZ::Z,
        })
    }
    /// 有向弧长 m。
    #[wasm_bindgen(js_name=arcLength)]
    pub fn arc_length(
        &mut self,
        center: usize,
        start: usize,
        end: usize,
        clockwise: bool,
        length_m: f32,
    ) -> Result<usize, JsValue> {
        self.add(C::ArcLengthPoints {
            center: Id(center),
            start: Id(start),
            end: Id(end),
            branch: branch(clockwise),
            length: length_m,
            plane_normal: XYZ::Z,
        })
    }
    /// 有向弧扫角 rad。
    #[wasm_bindgen(js_name=arcSweep)]
    pub fn arc_sweep(
        &mut self,
        center: usize,
        start: usize,
        end: usize,
        clockwise: bool,
        angle_rad: f32,
    ) -> Result<usize, JsValue> {
        self.add(C::ArcSweepAnglePoints {
            center: Id(center),
            start: Id(start),
            end: Id(end),
            branch: branch(clockwise),
            angle: angle_rad,
            plane_normal: XYZ::Z,
        })
    }
    /// 支撑直线和圆相切，left 为真时，圆心在从 a 到 b 的左侧。
    #[wasm_bindgen(js_name=lineCircleTangent)]
    pub fn line_circle_tangent(
        &mut self,
        a: usize,
        b: usize,
        center: usize,
        rim: usize,
        left: bool,
    ) -> Result<usize, JsValue> {
        self.add(C::TangentLineCirclePoints {
            line_start: Id(a),
            line_end: Id(b),
            center: Id(center),
            rim: Id(rim),
            side: if left { 1. } else { -1. },
            plane_normal: XYZ::Z,
        })
    }
    /// 支撑圆内切或外切。
    #[wasm_bindgen(js_name=circleTangent)]
    pub fn circle_tangent(
        &mut self,
        a: usize,
        ra: usize,
        b: usize,
        rb: usize,
        internal: bool,
    ) -> Result<usize, JsValue> {
        self.add(C::TangentCirclesPoints {
            center_a: Id(a),
            rim_a: Id(ra),
            center_b: Id(b),
            rim_b: Id(rb),
            mode: if internal {
                TangentMode::Internal
            } else {
                TangentMode::External
            },
        })
    }
}
