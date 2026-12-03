//! v4裸Edge参数关联的严格wire；复用原Line UV形状，无Face占位字段。
use super::super::*;
use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeStruct};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    edge_id: String,
    plane_id: String,
    origin: [f32; 2],
    direction: [f32; 2],
    parameter_range: [f32; 2],
}
impl Serialize for DirectBodyPlanarEdgeParameter {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let DirectBodyPCurveGeometry::Line { origin, direction } = &self.geometry else {
            return Err(serde::ser::Error::custom(
                "v4 native Edge关联仅支持Line pcurve",
            ));
        };
        let mut s = serializer.serialize_struct("DirectBodyPlanarEdgeParameter", 5)?;
        s.serialize_field("edge_id", &self.edge_id)?;
        s.serialize_field("plane_id", &self.plane_id)?;
        s.serialize_field("origin", origin)?;
        s.serialize_field("direction", direction)?;
        s.serialize_field("parameter_range", &self.parameter_range)?;
        s.end()
    }
}
impl<'de> Deserialize<'de> for DirectBodyPlanarEdgeParameter {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let x = Line::deserialize(d)?;
        Ok(Self {
            edge_id: x.edge_id,
            plane_id: x.plane_id,
            geometry: DirectBodyPCurveGeometry::Line {
                origin: x.origin,
                direction: x.direction,
            },
            parameter_range: x.parameter_range,
        })
    }
}
