//! 原Line UV逐字段保留；解析Plane投影只有唯一标记，不复制圆参数。
use super::super::*;
use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeStruct};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    face_id: String,
    loop_id: String,
    edge_index: usize,
    edge_id: String,
    origin: [f32; 2],
    direction: [f32; 2],
    parameter_range: [f32; 2],
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Projection {
    NativePlanar,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Projected {
    face_id: String,
    loop_id: String,
    edge_index: usize,
    edge_id: String,
    projection: Projection,
    parameter_range: [f32; 2],
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Wire {
    Line(Line),
    Projected(Projected),
}
impl Serialize for DirectBodyPCurve {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let count = match self.geometry {
            DirectBodyPCurveGeometry::Line { .. } => 7,
            _ => 6,
        };
        let mut s = serializer.serialize_struct("DirectBodyPCurve", count)?;
        s.serialize_field("face_id", &self.face_id)?;
        s.serialize_field("loop_id", &self.loop_id)?;
        s.serialize_field("edge_index", &self.edge_index)?;
        s.serialize_field("edge_id", &self.edge_id)?;
        match &self.geometry {
            DirectBodyPCurveGeometry::Line { origin, direction } => {
                s.serialize_field("origin", origin)?;
                s.serialize_field("direction", direction)?;
            }
            DirectBodyPCurveGeometry::NativePlanarProjection => {
                s.serialize_field("projection", &Projection::NativePlanar)?
            }
        }
        s.serialize_field("parameter_range", &self.parameter_range)?;
        s.end()
    }
}
impl<'de> Deserialize<'de> for DirectBodyPCurve {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match Wire::deserialize(d)? {
            Wire::Line(x) => Self {
                face_id: x.face_id,
                loop_id: x.loop_id,
                edge_index: x.edge_index,
                edge_id: x.edge_id,
                geometry: DirectBodyPCurveGeometry::Line {
                    origin: x.origin,
                    direction: x.direction,
                },
                parameter_range: x.parameter_range,
            },
            Wire::Projected(x) => {
                let Projection::NativePlanar = x.projection;
                Self {
                    face_id: x.face_id,
                    loop_id: x.loop_id,
                    edge_index: x.edge_index,
                    edge_id: x.edge_id,
                    geometry: DirectBodyPCurveGeometry::NativePlanarProjection,
                    parameter_range: x.parameter_range,
                }
            }
        })
    }
}
