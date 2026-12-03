//! 布尔三角面的平面 BSP 适配器。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_geometry::Plane;
use rcmg_spatial::{
    PlaneBspBuildError, PlaneBspBuildReport, PlaneBspNode, PlaneBspOptions, PlaneBspTree,
    PlanePartitionPrimitive, PlaneRelation, PlaneSplit,
};

/// 布尔运算三角面 primitive。
#[derive(Debug, Clone, PartialEq)]
pub struct Face<T: FloatScalar> {
    /// 按有向绕序排列的三个顶点；绕序决定面法向及实体内外方向。
    pub vertices: [XYZ<T>; 3],
}

impl<T: FloatScalar> Face<T> {
    /// 由三个有向顶点构造三角面，不执行退化性或共线性检查。
    pub const fn new(v0: XYZ<T>, v1: XYZ<T>, v2: XYZ<T>) -> Self {
        Self {
            vertices: [v0, v1, v2],
        }
    }

    /// 根据顶点绕序计算单位法向。
    ///
    /// 调用方应保证三角形非退化；法向方向遵循右手定则。
    pub fn normal(&self) -> XYZ<T> {
        (self.vertices[1] - self.vertices[0])
            .cross(self.vertices[2] - self.vertices[0])
            .normalize()
    }

    /// 构造经过三个顶点的有向平面。
    ///
    /// 平面方向与 [`Self::normal`] 一致；调用方应保证顶点不共线。
    pub fn plane(&self) -> Plane<T> {
        Plane::from_three_points(self.vertices[0], self.vertices[1], self.vertices[2])
    }

    /// 用平面裁剪三角形，并将两侧多边形重新三角化。
    pub fn split(&self, plane: &Plane<T>, epsilon: T) -> (Vec<Self>, Vec<Self>) {
        let mut front = Vec::with_capacity(4);
        let mut back = Vec::with_capacity(4);
        for index in 0..3 {
            let current = self.vertices[index];
            let next = self.vertices[(index + 1) % 3];
            let current_distance = plane.distance_to_point(current);
            let next_distance = plane.distance_to_point(next);
            if current_distance >= T::ZERO - epsilon {
                push_unique(&mut front, current, epsilon);
            }
            if current_distance <= epsilon {
                push_unique(&mut back, current, epsilon);
            }
            let crosses = (current_distance > epsilon && next_distance < T::ZERO - epsilon)
                || (current_distance < T::ZERO - epsilon && next_distance > epsilon);
            if crosses {
                let parameter = current_distance / (current_distance - next_distance);
                let intersection = current + (next - current) * parameter;
                push_unique(&mut front, intersection, epsilon);
                push_unique(&mut back, intersection, epsilon);
            }
        }
        (triangulate(&front), triangulate(&back))
    }
}

impl<T: FloatScalar> PlanePartitionPrimitive<T> for Face<T> {
    fn partition_plane(&self) -> Result<Plane<T>, PlaneBspBuildError> {
        let plane = self.plane();
        let n = plane.normal;
        if ![
            plane.origin.x,
            plane.origin.y,
            plane.origin.z,
            n.x,
            n.y,
            n.z,
        ]
        .into_iter()
        .all(finite)
            || n == XYZ::ZERO
        {
            return Err(PlaneBspBuildError::InvalidPrimitive);
        }
        Ok(plane)
    }

    fn classify_against(
        &self,
        plane: &Plane<T>,
        tolerance: T,
    ) -> Result<PlaneRelation, PlaneBspBuildError> {
        if !finite(tolerance) || tolerance < T::ZERO {
            return Err(PlaneBspBuildError::InvalidOptions);
        }
        let mut front = false;
        let mut back = false;
        for vertex in self.vertices {
            let distance = plane.distance_to_point(vertex);
            if !finite(distance) {
                return Err(PlaneBspBuildError::NumericalFailure);
            }
            front |= distance > tolerance;
            back |= distance < T::ZERO - tolerance;
        }
        Ok(match (front, back) {
            (true, true) => PlaneRelation::Spanning,
            (true, false) => PlaneRelation::Front,
            (false, true) => PlaneRelation::Back,
            (false, false) => PlaneRelation::Coplanar,
        })
    }

    fn split_by_plane(
        &self,
        plane: &Plane<T>,
        tolerance: T,
    ) -> Result<PlaneSplit<Self>, PlaneBspBuildError> {
        self.classify_against(plane, tolerance)?;
        let (front, back) = self.split(plane, tolerance);
        for fragment in front.iter().chain(&back) {
            fragment.partition_plane()?;
        }
        Ok(PlaneSplit::new(front, back))
    }
}

/// 布尔 BSP 节点兼容名称，节点实现归 `rcmg-spatial` 所有。
pub type BSPNode<T> = PlaneBspNode<Face<T>, T>;
/// 面分类兼容名称。
pub type FaceLocation = PlaneRelation;
/// 点分类兼容名称。
pub type PointLocation = PlaneRelation;

/// 布尔三角面 BSP 门面。
#[derive(Debug, Clone)]
pub struct BSPTree<T: FloatScalar> {
    inner: PlaneBspTree<Face<T>, T>,
}

impl<T: FloatScalar> BSPTree<T> {
    /// 创建使用默认空间预算与容差配置的空布尔 BSP 树。
    pub fn new() -> Self {
        Self {
            inner: PlaneBspTree::empty(PlaneBspOptions::default())
                .expect("默认平面 BSP 配置必须有效"),
        }
    }

    /// 从有向三角面构建 BSP 树，并返回可恢复的构建错误。
    ///
    /// `epsilon` 作为点到平面的绝对分类容差，其符号会被忽略；构建深度、
    /// 节点与分裂片段预算由 [`PlaneBspOptions`] 的默认策略统一控制。
    pub fn try_build(faces: Vec<Face<T>>, epsilon: T) -> Result<Self, PlaneBspBuildError> {
        let inner = PlaneBspTree::try_build(
            faces,
            PlaneBspOptions {
                tolerance: epsilon.abs(),
                ..Default::default()
            },
        )?;
        Ok(Self { inner })
    }

    /// 按树中有向分割平面对空间点进行前侧、后侧或共面分类。
    pub fn classify_point(&self, point: XYZ<T>) -> Result<PointLocation, PlaneBspBuildError> {
        self.inner.classify_point(point)
    }

    /// 对三角面执行 BSP 分类；跨越分割平面的面返回 `Spanning`。
    pub fn classify_face(&self, face: &Face<T>) -> Result<FaceLocation, PlaneBspBuildError> {
        self.inner.classify_primitive(face)
    }

    /// 返回只读根节点；空树没有根节点。
    pub fn root(&self) -> Option<&BSPNode<T>> {
        self.inner.root.as_deref()
    }

    /// 返回本次构建的节点、深度、分裂与预算使用诊断快照。
    pub fn report(&self) -> PlaneBspBuildReport {
        self.inner.report()
    }
}

fn finite<T: FloatScalar>(value: T) -> bool {
    value.abs() < T::ONE / T::ZERO
}

impl<T: FloatScalar> Default for BSPTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

fn triangulate<T: FloatScalar>(polygon: &[XYZ<T>]) -> Vec<Face<T>> {
    if polygon.len() < 3 {
        return Vec::new();
    }
    (1..polygon.len() - 1)
        .map(|index| Face::new(polygon[0], polygon[index], polygon[index + 1]))
        .collect()
}

fn push_unique<T: FloatScalar>(points: &mut Vec<XYZ<T>>, point: XYZ<T>, tolerance: T) {
    if points
        .last()
        .is_none_or(|previous| previous.distance_squared(point) > tolerance * tolerance)
    {
        points.push(point);
    }
}
