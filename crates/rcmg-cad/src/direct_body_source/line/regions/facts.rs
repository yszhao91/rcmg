//! 同一Plane组的真实稳定ID事实；产品只做TRS/像素投影，不再独立猜作者资格。
use super::*;
use crate::direct_body_source::DirectBodyPlane;
use alloc::collections::BTreeSet;
/// 已通过完整Source/Frame/native资格的目录事实；不代表整Plane排列或某笔编辑已获证。
#[derive(Debug, Clone)]
pub struct DirectBodyPlanarLineScope {
    /// 本笔源局部native工作平面。
    pub plane: DirectBodyPlane,
    /// 真实Face raw稳定ID；不带产品ModelReference前缀。
    pub faces: Vec<String>,
    /// 本Plane组的真实Edge raw稳定ID。
    pub edges: Vec<DirectBodyPlanarLineEdge>,
    /// 仅参与Edge端点的真实Vertex raw稳定ID，独立Point不冒充snap资格。
    pub vertices: Vec<DirectBodyPlanarLineVertex>,
}
/// 同次工作UV内获证的真实Edge；一份DTO同时携带身份/参数，不并行复制ID表。
#[derive(Debug, Clone, PartialEq)]
pub struct DirectBodyPlanarLineEdge {
    /// 同Source真实Edge raw稳定ID。
    pub edge_id: String,
    /// 相对于scope.plane的Line系数；整个原trim已对原WorldLine/原长度预算认证。
    pub working_curve: rcmg_topo::ParametricCurve2D,
    /// 原Edge native一维裁剪域；映射Frame不改变t或顺序。
    pub parameter_range: (f32, f32),
}
/// 同次已认证参数事实；产品不得再从world点反投影重写nativeUV。
#[derive(Debug, Clone, PartialEq)]
pub struct DirectBodyPlanarLineVertex {
    /// 原Source真实Vertex raw稳定ID。
    pub vertex_id: String,
    /// 相对于scope.plane的工作UV；来自原native声明/Face pcurve及获证Frame映射，非旧world点反猜。
    pub source_uv: [f32; 2],
    /// 该稳定Vertex原world点；仅供实例TRS/屏幕投影，保持原精度。
    pub source_point: [f32; 3],
}
impl Scope {
    fn facts(&self, source: &DirectBodySource) -> Result<DirectBodyPlanarLineScope, Error> {
        let vertices = self
            .edges
            .iter()
            .flat_map(|id| {
                let e = &self.decoded.topology.edges[id.0];
                [e.start_vertex.0, e.end_vertex.0]
            })
            .collect::<BTreeSet<_>>();
        let xyz = |p: XYZ<f32>| [p.x, p.y, p.z];
        Ok(DirectBodyPlanarLineScope {
            plane: DirectBodyPlane {
                origin: xyz(self.plane.origin),
                u_axis: xyz(self.plane.u_axis),
                v_axis: xyz(self.plane.v_axis),
            },
            faces: self
                .faces
                .iter()
                .map(|f| source.faces[f.0].id.clone())
                .collect(),
            edges: self
                .edges
                .iter()
                .map(|e| {
                    Ok(DirectBodyPlanarLineEdge {
                        edge_id: source.edges[e.0].id.clone(),
                        working_curve: self.working_curve(*e)?.clone(),
                        parameter_range: self.decoded.topology.edges[e.0].parameter_range,
                    })
                })
                .collect::<Result<Vec<_>, Error>>()?,
            vertices: vertices
                .into_iter()
                .map(|v| {
                    Ok(DirectBodyPlanarLineVertex {
                        vertex_id: source.vertices[v].id.clone(),
                        source_uv: self.vertex_uv(rcmg_topo::VertexId(v))?,
                        source_point: source.vertices[v].position,
                    })
                })
                .collect::<Result<Vec<_>, Error>>()?,
        })
    }
}
impl DirectBodySource {
    /// 从真实Face选择owner/nativePlane，返回完整native目录与raw稳定ID；不限制新UV在旧polygon内。
    /// 完整decode/验证及Frame/native投影只在上下文换代执行；本方法不构整Plane排列或批准编辑预算。
    pub fn planar_face_line_scope(
        &self,
        face_id: &str,
        budget: Budget,
    ) -> Result<DirectBodyPlanarLineScope, Error> {
        scope::Catalog::face(self, face_id, budget)?.facts(self)
    }
    /// 从显式native Plane读取完整同源目录；其它Plane和独立Point不成为候选，目录不批准整网编辑。
    pub fn planar_root_line_scope(
        &self,
        plane: DirectBodyPlane,
        budget: Budget,
    ) -> Result<DirectBodyPlanarLineScope, Error> {
        scope::Catalog::root(self, plane, budget)?.facts(self)
    }
}
