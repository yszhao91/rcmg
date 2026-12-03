//! Plane的旧wire顺序不变；曲面显式tag，绝不写一个虚构Plane。
use super::super::*;
use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeStruct};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Plane {
    id: String,
    plane: DirectBodyPlane,
    outer_loop: String,
    inner_loops: Vec<String>,
    reversed: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Surface {
    CurveExtrusion {
        curve_id: String,
        direction: [f32; 3],
    },
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Curved {
    id: String,
    surface: Surface,
    outer_loop: String,
    inner_loops: Vec<String>,
    reversed: bool,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Wire {
    Plane(Plane),
    Curved(Curved),
}
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum SurfaceRef<'a> {
    CurveExtrusion {
        curve_id: &'a str,
        direction: &'a [f32; 3],
    },
}
impl Serialize for DirectBodyFace {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("DirectBodyFace", 5)?;
        s.serialize_field("id", &self.id)?;
        match &self.surface {
            DirectBodyFaceSurface::Plane(plane) => s.serialize_field("plane", plane)?,
            DirectBodyFaceSurface::CurveExtrusion {
                curve_id,
                direction,
            } => s.serialize_field(
                "surface",
                &SurfaceRef::CurveExtrusion {
                    curve_id,
                    direction,
                },
            )?,
        }
        s.serialize_field("outer_loop", &self.outer_loop)?;
        s.serialize_field("inner_loops", &self.inner_loops)?;
        s.serialize_field("reversed", &self.reversed)?;
        s.end()
    }
}
impl<'de> Deserialize<'de> for DirectBodyFace {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Ok(match Wire::deserialize(d)? {
            Wire::Plane(x) => Self {
                id: x.id,
                surface: DirectBodyFaceSurface::Plane(x.plane),
                outer_loop: x.outer_loop,
                inner_loops: x.inner_loops,
                reversed: x.reversed,
            },
            Wire::Curved(x) => {
                let Surface::CurveExtrusion {
                    curve_id,
                    direction,
                } = x.surface;
                Self {
                    id: x.id,
                    surface: DirectBodyFaceSurface::CurveExtrusion {
                        curve_id,
                        direction,
                    },
                    outer_loop: x.outer_loop,
                    inner_loops: x.inner_loops,
                    reversed: x.reversed,
                }
            }
        })
    }
}
