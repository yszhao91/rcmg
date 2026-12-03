//! 按父面/父面角顺序继承材质并生成 LINEAR_ALL UV，不跨面平均接缝。

use super::{CatmullClarkAttributeError as Error, CatmullClarkAttributes};
use alloc::vec::Vec;

pub(super) fn refine(
    input: &CatmullClarkAttributes,
    faces: usize,
    output_corners: usize,
    face_size: impl Fn(usize) -> usize,
) -> Result<CatmullClarkAttributes, Error> {
    let face_materials = input.face_materials.as_ref().map(|materials| {
        let mut output = Vec::with_capacity(output_corners / 4);
        for (face, material) in materials.iter().enumerate() {
            output.extend(core::iter::repeat_n(*material, face_size(face)));
        }
        output
    });
    let mut corner_uvs = Vec::with_capacity(input.corner_uvs.len());
    for (channel, input_uvs) in input.corner_uvs.iter().enumerate() {
        let mut output = Vec::with_capacity(output_corners);
        let mut offset = 0;
        for face in 0..faces {
            let size = face_size(face);
            let values = &input_uvs[offset..offset + size];
            let mut sum = [0.0_f64; 2];
            for value in values {
                for axis in 0..2 {
                    sum[axis] += f64::from(value[axis]);
                }
            }
            let center = sum.map(|value| (value / size as f64) as f32);
            for slot in 0..size {
                let refined = [
                    values[slot],
                    midpoint(values[slot], values[(slot + 1) % size]),
                    center,
                    midpoint(values[(slot + size - 1) % size], values[slot]),
                ];
                if refined.iter().flatten().any(|value| !value.is_finite()) {
                    return Err(Error::NonFiniteUv {
                        channel,
                        corner: output.len(),
                    });
                }
                output.extend(refined);
            }
            offset += size;
        }
        corner_uvs.push(output);
    }
    Ok(CatmullClarkAttributes {
        face_materials,
        corner_uvs,
    })
}

fn midpoint(first: [f32; 2], second: [f32; 2]) -> [f32; 2] {
    core::array::from_fn(|axis| ((f64::from(first[axis]) + f64::from(second[axis])) * 0.5) as f32)
}
