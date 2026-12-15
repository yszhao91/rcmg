//! 原生控制点关系。平面法向按 xyz 输入，无量纲。
use super::*;
use rcmg_cad::constraints::DistanceSide;
fn distance_side(value: &str) -> Result<DistanceSide, JsValue> {
    match value {
        "left" => Ok(DistanceSide::Left),
        "right" => Ok(DistanceSide::Right),
        "unsigned" => Ok(DistanceSide::Unsigned),
        _ => Err(error("InvalidDistanceSide")),
    }
}
#[wasm_bindgen]
impl ConstraintSketch {
    /// 点到支撑线法距 m，side 取 left/right/unsigned。
    #[wasm_bindgen(js_name=pointLineDistancePoints)]
    pub fn point_line_distance_points(
        &mut self,
        point: usize,
        start: usize,
        end: usize,
        distance_m: f32,
        side: &str,
        plane_normal: &[f32],
    ) -> Result<usize, JsValue> {
        self.add(C::PointLineDistancePoints {
            point: Id(point),
            start: Id(start),
            end: Id(end),
            distance: distance_m,
            side: distance_side(side)?,
            plane_normal: entities::vector(plane_normal)?,
        })
    }
    /// endpoints 按 a0,a1,b0,b1 传入。两线平行且法距为指定 m，side 取 left/right/unsigned。
    #[wasm_bindgen(js_name=parallelDistancePoints)]
    pub fn parallel_distance_points(
        &mut self,
        endpoints: &[u32],
        distance_m: f32,
        side: &str,
        plane_normal: &[f32],
    ) -> Result<usize, JsValue> {
        let [a0, a1, b0, b1] = endpoints else {
            return Err(error("ExpectedFourEndpoints"));
        };
        self.add(C::ParallelDistancePoints {
            a0: Id(*a0 as usize),
            a1: Id(*a1 as usize),
            b0: Id(*b0 as usize),
            b1: Id(*b1 as usize),
            distance: distance_m,
            side: distance_side(side)?,
            plane_normal: entities::vector(plane_normal)?,
        })
    }
    /// 三点共线。
    #[wasm_bindgen(js_name=collinear)]
    pub fn collinear(
        &mut self,
        point_a: usize,
        point_b: usize,
        point_c: usize,
    ) -> Result<usize, JsValue> {
        self.add(C::Collinear {
            point_a: Id(point_a),
            point_b: Id(point_b),
            point_c: Id(point_c),
        })
    }
    /// 两段距离相等。
    #[wasm_bindgen(js_name=equalDistance)]
    pub fn equal_distance(
        &mut self,
        entity_a: usize,
        entity_b: usize,
        entity_c: usize,
        entity_d: usize,
    ) -> Result<usize, JsValue> {
        self.add(C::EqualDistance {
            entity_a: Id(entity_a),
            entity_b: Id(entity_b),
            entity_c: Id(entity_c),
            entity_d: Id(entity_d),
        })
    }
    /// 锁定 x/y/z 坐标，单位 m。
    #[wasm_bindgen(js_name=lockCoordinate)]
    pub fn lock_coordinate(
        &mut self,
        entity: usize,
        axis: &str,
        value_m: f32,
    ) -> Result<usize, JsValue> {
        self.add(C::LockCoordinate {
            entity: Id(entity),
            axis: match axis {
                "x" => ConstraintAxis::X,
                "y" => ConstraintAxis::Y,
                "z" => ConstraintAxis::Z,
                _ => return Err(error("InvalidAxis")),
            },
            value: value_m,
        })
    }
    /// 固定原生实体全部自由度。
    #[wasm_bindgen(js_name=fixed)]
    pub fn fixed(&mut self, entity: usize) -> Result<usize, JsValue> {
        self.add(C::Fixed { entity: Id(entity) })
    }
    /// 点在线上。
    #[wasm_bindgen(js_name=pointOnLine)]
    pub fn point_on_line(&mut self, point: usize, line: usize) -> Result<usize, JsValue> {
        self.add(C::PointOnLine {
            point: Id(point),
            line: Id(line),
        })
    }
    /// 点在圆上。
    #[wasm_bindgen(js_name=pointOnCircle)]
    pub fn point_on_circle(&mut self, point: usize, circle: usize) -> Result<usize, JsValue> {
        self.add(C::PointOnCircle {
            point: Id(point),
            circle: Id(circle),
        })
    }
    /// 点位于直线中点。
    #[wasm_bindgen(js_name=lineMidpoint)]
    pub fn line_midpoint(&mut self, point: usize, line: usize) -> Result<usize, JsValue> {
        self.add(C::Midpoint {
            point: Id(point),
            line: Id(line),
        })
    }
    /// endpoints 按 a0,a1,b0,b1 传入。两点对夹角 rad，branch 取 minor/reflex/cw/ccw。
    #[wasm_bindgen(js_name=anglePoints)]
    pub fn angle_points(
        &mut self,
        endpoints: &[u32],
        angle_rad: f32,
        branch: &str,
        plane_normal: &[f32],
    ) -> Result<usize, JsValue> {
        let [a0, a1, b0, b1] = endpoints else {
            return Err(error("ExpectedFourEndpoints"));
        };
        self.add(C::AnglePoints {
            a0: Id(*a0 as usize),
            a1: Id(*a1 as usize),
            b0: Id(*b0 as usize),
            b1: Id(*b1 as usize),
            angle: angle_rad,
            branch: primitives::angle_branch(branch)?,
            plane_normal: entities::vector(plane_normal)?,
        })
    }
    /// 两组三点角等大。各按起点、顶点、终点传入，角度分支分别指定。
    #[wasm_bindgen(js_name=equalAnglePoints)]
    pub fn equal_angle_points(
        &mut self,
        points: &[u32],
        branch_a: &str,
        branch_b: &str,
        plane_normal: &[f32],
    ) -> Result<usize, JsValue> {
        let [a0, apex_a, a1, b0, apex_b, b1] = points else {
            return Err(error("ExpectedTwoAngleTriples"));
        };
        self.add(C::EqualAnglePoints {
            a0: Id(*a0 as usize),
            apex_a: Id(*apex_a as usize),
            a1: Id(*a1 as usize),
            b0: Id(*b0 as usize),
            apex_b: Id(*apex_b as usize),
            b1: Id(*b1 as usize),
            branch_a: primitives::angle_branch(branch_a)?,
            branch_b: primitives::angle_branch(branch_b)?,
            plane_normal: entities::vector(plane_normal)?,
        })
    }
    /// 两点对平行。
    #[wasm_bindgen(js_name=parallelPoints)]
    pub fn parallel_points(
        &mut self,
        a0: usize,
        a1: usize,
        b0: usize,
        b1: usize,
    ) -> Result<usize, JsValue> {
        self.add(C::ParallelPoints {
            a0: Id(a0),
            a1: Id(a1),
            b0: Id(b0),
            b1: Id(b1),
        })
    }
    /// 两点对垂直。
    #[wasm_bindgen(js_name=perpendicularPoints)]
    pub fn perpendicular_points(
        &mut self,
        a0: usize,
        a1: usize,
        b0: usize,
        b1: usize,
    ) -> Result<usize, JsValue> {
        self.add(C::PerpendicularPoints {
            a0: Id(a0),
            a1: Id(a1),
            b0: Id(b0),
            b1: Id(b1),
        })
    }
    /// 点在支撑直线上。
    #[wasm_bindgen(js_name=pointOnLinePoints)]
    pub fn point_on_line_points(
        &mut self,
        point: usize,
        start: usize,
        end: usize,
    ) -> Result<usize, JsValue> {
        self.add(C::PointOnLinePoints {
            point: Id(point),
            start: Id(start),
            end: Id(end),
        })
    }
    /// 点在原点出发的射线上。
    #[wasm_bindgen(js_name=pointOnRayPoints)]
    pub fn point_on_ray_points(
        &mut self,
        point: usize,
        origin: usize,
        through: usize,
    ) -> Result<usize, JsValue> {
        self.add(C::PointOnRayPoints {
            point: Id(point),
            origin: Id(origin),
            through: Id(through),
        })
    }
    /// 两点关于轴线对称。
    #[wasm_bindgen(js_name=symmetricPoints)]
    pub fn symmetric_points(
        &mut self,
        a: usize,
        b: usize,
        axis_start: usize,
        axis_end: usize,
    ) -> Result<usize, JsValue> {
        self.add(C::SymmetricPoints {
            a: Id(a),
            b: Id(b),
            axis_start: Id(axis_start),
            axis_end: Id(axis_end),
        })
    }
    /// 平面点关于轴线对称，需独立锁定平面。
    #[wasm_bindgen(js_name=planarSymmetricPoints)]
    pub fn planar_symmetric_points(
        &mut self,
        a: usize,
        b: usize,
        axis_start: usize,
        axis_end: usize,
        plane_normal: &[f32],
    ) -> Result<usize, JsValue> {
        self.add(C::PlanarSymmetricPoints {
            a: Id(a),
            b: Id(b),
            axis_start: Id(axis_start),
            axis_end: Id(axis_end),
            plane_normal: entities::vector(plane_normal)?,
        })
    }
}
