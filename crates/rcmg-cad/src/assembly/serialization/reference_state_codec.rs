//! 配合参考状态的稳定 schema 转换。

use super::*;
use rcmg_geometry::CoordinateSystem;

impl AssemblySerializer {
    pub(super) fn mate_reference_to_schema(
        state: MateReferenceState,
    ) -> MateReferenceStateSchema {
        MateReferenceStateSchema {
            relative_frame: state.relative_frame.map(|frame| MateReferenceFrameSchema {
                origin: xyz_to_array(frame.origin),
                x_axis: xyz_to_array(frame.x_axis),
                y_axis: xyz_to_array(frame.y_axis),
                z_axis: xyz_to_array(frame.z_axis),
            }),
            scalar_offset: state.scalar_offset,
        }
    }

    pub(super) fn mate_reference_from_schema(
        schema: &MateReferenceStateSchema,
    ) -> Result<MateReferenceState, SerializationError> {
        let relative_frame = schema.relative_frame.as_ref().map(|frame| CoordinateSystem {
            origin: array_to_xyz(frame.origin),
            x_axis: array_to_xyz(frame.x_axis),
            y_axis: array_to_xyz(frame.y_axis),
            z_axis: array_to_xyz(frame.z_axis),
        });
        let state = MateReferenceState {
            relative_frame,
            scalar_offset: schema.scalar_offset,
        };
        if !state.is_valid() {
            return Err(SerializationError::FormatError(
                "配合参考状态不是有限的单位正交右手坐标架".into(),
            ));
        }
        Ok(state)
    }
}

fn xyz_to_array(value: XYZ<f32>) -> [f32; 3] {
    [value.x, value.y, value.z]
}

fn array_to_xyz(value: [f32; 3]) -> XYZ<f32> {
    XYZ::new(value[0], value[1], value[2])
}
