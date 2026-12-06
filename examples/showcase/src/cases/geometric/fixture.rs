//! 仅构造作者几何与原约束；没有方程、迭代或雅可比的第二实现。

use rcmg_cad::constraints::{Constraint, ConstraintAxis, EntityId, GeometricEntity as Entity};
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;

pub struct Fixture {
    pub entities: Vec<Entity>,
    pub fixed: Vec<EntityId>,
    pub constraints: Vec<Constraint>,
}
impl Fixture {
    pub fn new() -> Self {
        Self {
            entities: vec![],
            fixed: vec![],
            constraints: vec![],
        }
    }
    pub fn entity(&mut self, e: Entity, fixed: bool) -> EntityId {
        let id = EntityId(self.entities.len());
        self.entities.push(e);
        if fixed {
            self.fixed.push(id);
        }
        id
    }
    pub fn point(&mut self, x: f32, y: f32, z: f32, fixed: bool) -> EntityId {
        self.entity(Entity::Point(XYZ::new(x, y, z)), fixed)
    }
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], fixed: bool) -> EntityId {
        self.entity(
            Entity::Line {
                start: XYZ::new(a[0], a[1], 0.),
                end: XYZ::new(b[0], b[1], 0.),
            },
            fixed,
        )
    }
    pub fn circle(&mut self, c: [f32; 2], r: f32, fixed: bool) -> EntityId {
        self.entity(
            Entity::Circle {
                center: XYZ::new(c[0], c[1], 0.),
                radius: r,
                normal: XYZ::new(0., 0., 1.),
            },
            fixed,
        )
    }
    pub fn curve(&mut self, curve: ParametricCurve, fixed: bool) -> EntityId {
        self.entity(Entity::Curve(curve), fixed)
    }
    pub fn plane_lock(&mut self, p: EntityId) {
        self.constraints.push(Constraint::LockCoordinate {
            entity: p,
            axis: ConstraintAxis::Z,
            value: 0.,
        });
    }
    pub fn primary(&mut self, c: Constraint) {
        self.constraints.insert(0, c);
    }
}
