//! 从原 CAD Integrals 迁入的完整四面体矩；不再用质心点质量近似。
use rcmg_core::{XYZ, reduction::CompensatedSum};
use rcmg_geometry::{Point3, Triangle3};

#[derive(Default)]
pub(super) struct Moments {
    pub area: CompensatedSum<f64>,
    pub surface_first: [CompensatedSum<f64>; 3],
    pub volume: CompensatedSum<f64>,
    pub first: [CompensatedSum<f64>; 3],
    pub square: [CompensatedSum<f64>; 3],
    pub product: [CompensatedSum<f64>; 3],
}
impl Moments {
    pub fn add(&mut self, vertices: [XYZ<f64>; 3], with_volume: bool) {
        let [a, b, c] = vertices;
        // 原几何面积原语仍归Geometry；Mesh只负责面片归约和边界矩积分。
        let [p, q, r] = vertices.map(|v| Point3::new(v.x, v.y, v.z));
        let area = Triangle3::new(p, q, r).area();
        self.area.add(area);
        let positions = vertices.map(|p| [p.x, p.y, p.z]);
        for (axis, integral) in self.surface_first.iter_mut().enumerate() {
            integral
                .add(area * (positions[0][axis] + positions[1][axis] + positions[2][axis]) / 3.0);
        }
        if !with_volume {
            return;
        }
        let volume = a.dot(b.cross(c)) / 6.0;
        self.volume.add(volume);
        let [a, b, c] = positions;
        for axis in 0..3 {
            self.first[axis].add(volume * (a[axis] + b[axis] + c[axis]) / 4.0);
            self.square[axis].add(
                volume
                    * (a[axis] * a[axis]
                        + b[axis] * b[axis]
                        + c[axis] * c[axis]
                        + a[axis] * b[axis]
                        + a[axis] * c[axis]
                        + b[axis] * c[axis])
                    / 10.0,
            );
        }
        for (i, (x, y)) in [(0, 1), (0, 2), (1, 2)].into_iter().enumerate() {
            self.product[i].add(
                volume
                    * (2.0 * (a[x] * a[y] + b[x] * b[y] + c[x] * c[y])
                        + a[x] * b[y]
                        + a[y] * b[x]
                        + a[x] * c[y]
                        + a[y] * c[x]
                        + b[x] * c[y]
                        + b[y] * c[x])
                    / 20.0,
            );
        }
    }
}
