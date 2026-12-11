//! O(V+F+C)的原顶点索引聚合；一次工作区复用，不做逐顶点扫描全网格。
use super::{
    MeshDisplacementBudget as Budget, MeshDisplacementError as Error, MeshDisplacementLimits,
};
use crate::{IndexedPolygonMesh, polygon_unit_normal};
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

fn tick(work: &mut usize, control: &mut impl FnMut(usize) -> bool) -> Result<(), Error> {
    *work = work.checked_add(1).ok_or(Error::SizeOverflow)?;
    if control(*work) {
        Ok(())
    } else {
        Err(Error::Cancelled)
    }
}
fn capacity(resource: Budget, requested: usize, maximum: usize) -> Result<(), Error> {
    if requested > maximum {
        Err(Error::BudgetExceeded {
            resource,
            requested,
            maximum,
        })
    } else {
        Ok(())
    }
}
fn allocated<T: Clone>(len: usize, value: T) -> Result<Vec<T>, Error> {
    let mut result = Vec::new();
    result
        .try_reserve_exact(len)
        .map_err(|_| Error::Allocation)?;
    result.resize(len, value);
    Ok(result)
}

/// 按各相邻面单位Newell法向的等权平均方向移动顶点，距离与坐标同单位（Xor为m）。
///
/// 输入原IndexedPolygonMesh，直接保留原顶点/面角身份；返回同序位置，面列表借用不改。
/// 原生f32/f64支持，不先窄化f64。面须至少三角且无重复顶点引用，不要求闭合或流形。
/// 不认证面自交/平面性；孤立点保持，平均方向相消明确拒绝，零距离只校验基本数据。
/// 这是顶点变形，立方体支撑面不会等距移动；不重建拓扑、不消除自交、不生成实体壳。
/// O(V+F+C)时间，O(V+最大单面角)暂存；输入容量先检查，索引/数值失败不返回部分成功。
/// control累积逻辑记录数；顶点/面角/输出阶段可取消，单面法向的O(max_face_corners)过程不可中断。
pub fn displace_vertices_by_face_normals<T: FloatScalar + Into<f64>>(
    mesh: &IndexedPolygonMesh<T>,
    distance: T,
    limits: MeshDisplacementLimits,
    mut control: impl FnMut(usize) -> bool,
) -> Result<Vec<[T; 3]>, Error> {
    if T::MANTISSA_DIGITS > 53 {
        return Err(Error::UnsupportedScalarPrecision);
    }
    let d: f64 = distance.into();
    if !d.is_finite() {
        return Err(Error::InvalidDistance);
    }
    if T::from_f64(d) != distance {
        return Err(Error::UnsupportedScalarPrecision);
    }
    let mut work = 0;
    if !control(work) {
        return Err(Error::Cancelled);
    }
    capacity(Budget::Vertices, mesh.vertices.len(), limits.max_vertices)?;
    capacity(Budget::Faces, mesh.faces.len(), limits.max_faces)?;
    let mut corners = 0_usize;
    let mut largest = 0;
    for face in &mesh.faces {
        tick(&mut work, &mut control)?;
        capacity(Budget::FaceCorners, face.len(), limits.max_face_corners)?;
        corners = corners.checked_add(face.len()).ok_or(Error::SizeOverflow)?;
        capacity(Budget::Corners, corners, limits.max_corners)?;
        largest = largest.max(face.len());
    }
    for (vertex, p) in mesh.vertices.iter().enumerate() {
        tick(&mut work, &mut control)?;
        if p.iter().any(|&v| {
            let x: f64 = v.into();
            !x.is_finite() || T::from_f64(x) != v
        }) {
            return Err(Error::InvalidVertex { vertex });
        }
    }
    let mut marks = allocated(mesh.vertices.len(), 0_usize)?;
    for (face, indices) in mesh.faces.iter().enumerate() {
        if indices.len() < 3 {
            return Err(Error::InvalidFace { face });
        }
        let tag = face.checked_add(1).ok_or(Error::SizeOverflow)?;
        for (corner, &vertex) in indices.iter().enumerate() {
            tick(&mut work, &mut control)?;
            let mark = marks.get_mut(vertex).ok_or(Error::InvalidIndex {
                face,
                corner,
                vertex,
            })?;
            if *mark == tag {
                return Err(Error::InvalidFace { face });
            }
            *mark = tag;
        }
    }
    let mut output = Vec::new();
    output
        .try_reserve_exact(mesh.vertices.len())
        .map_err(|_| Error::Allocation)?;
    if distance == T::ZERO {
        for p in &mesh.vertices {
            tick(&mut work, &mut control)?;
            output.push(*p);
        }
        return Ok(output);
    }
    let mut sums = allocated(mesh.vertices.len(), XYZ::<f64>::ZERO)?;
    let mut workspace = Vec::new();
    workspace
        .try_reserve_exact(largest)
        .map_err(|_| Error::Allocation)?;
    for (face, indices) in mesh.faces.iter().enumerate() {
        tick(&mut work, &mut control)?;
        workspace.clear();
        for &vertex in indices {
            tick(&mut work, &mut control)?;
            workspace.push(mesh.vertices[vertex].map(Into::into));
        }
        let [x, y, z] =
            polygon_unit_normal(&workspace).map_err(|reason| Error::FaceNormal { face, reason })?;
        for &vertex in indices {
            sums[vertex] += XYZ::new(x, y, z);
        }
    }
    for (vertex, (&point, sum)) in mesh.vertices.iter().zip(sums).enumerate() {
        tick(&mut work, &mut control)?;
        if marks[vertex] == 0 {
            output.push(point);
            continue;
        }
        let normal = sum
            .try_normalize()
            .ok_or(Error::AmbiguousVertexNormal { vertex })?;
        let moved = core::array::from_fn(|axis| {
            let n = [normal.x, normal.y, normal.z][axis];
            if n == 0. {
                point[axis]
            } else {
                T::from_f64(Into::<f64>::into(point[axis]) + n * d)
            }
        });
        if moved.iter().any(|&v| !Into::<f64>::into(v).is_finite()) {
            return Err(Error::NumericRange { vertex });
        }
        if moved == point {
            return Err(Error::NumericResolution { vertex });
        }
        output.push(moved);
    }
    Ok(output)
}
