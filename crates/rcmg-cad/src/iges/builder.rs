//! IGES 几何实体的程序化构造接口。

use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::{IgesEntity, IgesFile};

impl IgesFile {
    /// 添加点实体
    pub fn add_point(&mut self, sequence: i32, coords: XYZ<f32>) {
        self.entities
            .insert(sequence, IgesEntity::Point { sequence, coords });
    }

    /// 添加直线实体
    pub fn add_line(&mut self, sequence: i32, start: XYZ<f32>, end: XYZ<f32>) {
        self.entities.insert(
            sequence,
            IgesEntity::Line {
                sequence,
                start,
                end,
            },
        );
    }

    /// 添加圆弧实体
    pub fn add_circular_arc(
        &mut self,
        sequence: i32,
        center: XYZ<f32>,
        start: XYZ<f32>,
        end: XYZ<f32>,
    ) {
        self.entities.insert(
            sequence,
            IgesEntity::CircularArc {
                sequence,
                center,
                start,
                end,
            },
        );
    }

    /// 添加 NURBS 曲线
    #[expect(
        clippy::too_many_arguments,
        reason = "IGES 126 实体字段需与标准记录逐项对应"
    )]
    pub fn add_nurbs_curve(
        &mut self,
        sequence: i32,
        degree: i32,
        control_points: Vec<XYZ<f32>>,
        weights: Vec<f32>,
        knots: Vec<f32>,
        u_min: f32,
        u_max: f32,
    ) {
        let num_control_points = control_points.len() as i32;
        self.entities.insert(
            sequence,
            IgesEntity::NurbsCurve {
                sequence,
                degree,
                num_control_points,
                control_points,
                weights,
                knots,
                u_min,
                u_max,
            },
        );
    }

    /// 添加 NURBS 曲面
    #[expect(
        clippy::too_many_arguments,
        reason = "IGES 128 实体字段需与标准记录逐项对应"
    )]
    pub fn add_nurbs_surface(
        &mut self,
        sequence: i32,
        u_degree: i32,
        v_degree: i32,
        control_points: Vec<Vec<XYZ<f32>>>,
        weights: Vec<Vec<f32>>,
        u_knots: Vec<f32>,
        v_knots: Vec<f32>,
        u_range: (f32, f32),
        v_range: (f32, f32),
    ) {
        let num_u_control_points = control_points.len() as i32;
        let num_v_control_points = if !control_points.is_empty() {
            control_points[0].len() as i32
        } else {
            0
        };

        self.entities.insert(
            sequence,
            IgesEntity::NurbsSurface {
                sequence,
                u_degree,
                v_degree,
                num_u_control_points,
                num_v_control_points,
                control_points,
                weights,
                u_knots,
                v_knots,
                u_range,
                v_range,
            },
        );
    }

    /// 添加平面
    pub fn add_plane(
        &mut self,
        sequence: i32,
        a: f32,
        b: f32,
        c: f32,
        d: f32,
        boundary_curve: Option<i32>,
    ) {
        self.entities.insert(
            sequence,
            IgesEntity::Plane {
                sequence,
                a,
                b,
                c,
                d,
                boundary_curve,
            },
        );
    }

    /// 添加圆柱面
    pub fn add_cylindrical_surface(
        &mut self,
        sequence: i32,
        axis_point: XYZ<f32>,
        axis_direction: XYZ<f32>,
        radius: f32,
    ) {
        self.entities.insert(
            sequence,
            IgesEntity::CylindricalSurface {
                sequence,
                axis_point,
                axis_direction,
                radius,
            },
        );
    }

    /// 添加球面
    pub fn add_spherical_surface(&mut self, sequence: i32, center: XYZ<f32>, radius: f32) {
        self.entities.insert(
            sequence,
            IgesEntity::SphericalSurface {
                sequence,
                center,
                radius,
            },
        );
    }

    /// 添加圆锥面
    pub fn add_conical_surface(
        &mut self,
        sequence: i32,
        apex: XYZ<f32>,
        axis_direction: XYZ<f32>,
        semi_angle: f32,
    ) {
        self.entities.insert(
            sequence,
            IgesEntity::ConicalSurface {
                sequence,
                apex,
                axis_direction,
                semi_angle,
            },
        );
    }

    /// 添加圆环面
    pub fn add_toroidal_surface(
        &mut self,
        sequence: i32,
        center: XYZ<f32>,
        axis_direction: XYZ<f32>,
        major_radius: f32,
        minor_radius: f32,
    ) {
        self.entities.insert(
            sequence,
            IgesEntity::ToroidalSurface {
                sequence,
                center,
                axis_direction,
                major_radius,
                minor_radius,
            },
        );
    }
}
