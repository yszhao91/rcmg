//! 旧Edge字段逐序输出；v3弧只有curve_id，不允许混入Line支撑。
use super::super::*;
use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeStruct};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    id: String,
    start_vertex: String,
    end_vertex: String,
    line_start: [f32; 3],
    line_end: [f32; 3],
    parameter_range: [f32; 2],
    degenerate: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arc {
    id: String,
    start_vertex: String,
    end_vertex: String,
    curve_id: String,
    parameter_range: [f32; 2],
    degenerate: bool,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Wire {
    Line(Line),
    Arc(Arc),
}
impl Serialize for DirectBodyEdge {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let count = match self.geometry {
            DirectBodyEdgeGeometry::Line(_) => 7,
            _ => 6,
        };
        let mut s = serializer.serialize_struct("DirectBodyEdge", count)?;
        s.serialize_field("id", &self.id)?;
        s.serialize_field("start_vertex", &self.start_vertex)?;
        s.serialize_field("end_vertex", &self.end_vertex)?;
        match &self.geometry {
            DirectBodyEdgeGeometry::Line(line) => {
                s.serialize_field("line_start", &line.start)?;
                s.serialize_field("line_end", &line.end)?;
            }
            DirectBodyEdgeGeometry::CircularArc { curve_id } => {
                s.serialize_field("curve_id", curve_id)?
            }
        }
        s.serialize_field("parameter_range", &self.parameter_range)?;
        s.serialize_field("degenerate", &self.degenerate)?;
        s.end()
    }
}
impl<'de> Deserialize<'de> for DirectBodyEdge {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match Wire::deserialize(d)? {
            Wire::Line(x) => Self {
                id: x.id,
                start_vertex: x.start_vertex,
                end_vertex: x.end_vertex,
                geometry: DirectBodyEdgeGeometry::Line(DirectBodyLine {
                    start: x.line_start,
                    end: x.line_end,
                }),
                parameter_range: x.parameter_range,
                degenerate: x.degenerate,
            },
            Wire::Arc(x) => Self {
                id: x.id,
                start_vertex: x.start_vertex,
                end_vertex: x.end_vertex,
                geometry: DirectBodyEdgeGeometry::CircularArc {
                    curve_id: x.curve_id,
                },
                parameter_range: x.parameter_range,
                degenerate: x.degenerate,
            },
        })
    }
}
