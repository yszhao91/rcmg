//! 同一误差受控边界上的有符号四面体积分。

use super::validation::{validate_closed_solid, validate_options};
use super::{ExactMassProperties, ExactMassPropertiesError, ExactMassPropertiesOptions};
use rcmg_topo::{BRepTopology, TessellationOptions, tessellate_brep};

/// 对闭合 B-Rep 执行有符号四面体边界积分。
pub fn compute_exact_mass_properties(
    topology: &BRepTopology,
    options: ExactMassPropertiesOptions,
) -> Result<ExactMassProperties, ExactMassPropertiesError> {
    let _trace = crate::exact_boolean_trace::stage("mass-total");
    crate::exact_boolean_trace::data(format_args!(
        "mass-input faces={} chord_tolerance={} max_curve_depth={} volume_tolerance={}",
        topology.faces.len(),
        options.chord_tolerance,
        options.max_curve_depth,
        options.volume_tolerance,
    ));
    let validation_trace = crate::exact_boolean_trace::stage("mass-validation");
    validate_options(options)?;
    validate_closed_solid(topology)?;
    drop(validation_trace);
    let mesh = {
        let _trace = crate::exact_boolean_trace::stage("mass-tessellation");
        tessellate_brep(
            topology,
            TessellationOptions {
                chord_tolerance: options.chord_tolerance,
                max_curve_depth: options.max_curve_depth,
            },
        )
        .map_err(ExactMassPropertiesError::Tessellation)?
    };
    crate::exact_boolean_trace::data(format_args!(
        "mass-mesh vertices={} triangles={}",
        mesh.vertices.len(),
        mesh.triangles.len(),
    ));
    let _trace = crate::exact_boolean_trace::stage("mass-integration");
    let reference = mesh
        .vertices
        .first()
        .map(|value| [value.x as f64, value.y as f64, value.z as f64])
        .ok_or(ExactMassPropertiesError::DegenerateVolume)?;
    let mut integral = Integrals::default();
    for triangle in &mesh.triangles {
        let vertices = triangle.map(|index| {
            let value = mesh.vertices[index];
            [
                value.x as f64 - reference[0],
                value.y as f64 - reference[1],
                value.z as f64 - reference[2],
            ]
        });
        integral.add_tetrahedron(vertices);
    }
    if !integral.volume.is_finite() || integral.volume.abs() <= options.volume_tolerance {
        return Err(ExactMassPropertiesError::DegenerateVolume);
    }
    let boundary_signed_volume = integral.volume;
    if integral.volume < 0.0 {
        integral.negate();
    }
    let local_centroid = integral.first.map(|value| value / integral.volume);
    let centroid = core::array::from_fn(|axis| local_centroid[axis] + reference[axis]);
    let inertia_reference = integral.inertia_about_origin();
    let inertia_centroid = subtract(
        inertia_reference,
        parallel_axis(integral.volume, local_centroid),
    );
    let inertia_origin = add(inertia_centroid, parallel_axis(integral.volume, centroid));
    Ok(ExactMassProperties {
        boundary_signed_volume,
        volume: integral.volume,
        centroid,
        inertia_about_origin: inertia_origin,
        inertia_about_centroid: inertia_centroid,
        triangle_count: mesh.triangles.len(),
    })
}

#[derive(Default)]
struct Integrals {
    volume: f64,
    first: [f64; 3],
    square: [f64; 3],
    product: [f64; 3],
}

impl Integrals {
    fn add_tetrahedron(&mut self, vertices: [[f64; 3]; 3]) {
        let [a, b, c] = vertices;
        let volume = dot(a, cross(b, c)) / 6.0;
        self.volume += volume;
        for axis in 0..3 {
            self.first[axis] += volume * (a[axis] + b[axis] + c[axis]) / 4.0;
            self.square[axis] += volume
                * (a[axis] * a[axis]
                    + b[axis] * b[axis]
                    + c[axis] * c[axis]
                    + a[axis] * b[axis]
                    + a[axis] * c[axis]
                    + b[axis] * c[axis])
                / 10.0;
        }
        self.product[0] += mixed_product(volume, a, b, c, 0, 1);
        self.product[1] += mixed_product(volume, a, b, c, 0, 2);
        self.product[2] += mixed_product(volume, a, b, c, 1, 2);
    }

    fn negate(&mut self) {
        self.volume = -self.volume;
        self.first = self.first.map(|value| -value);
        self.square = self.square.map(|value| -value);
        self.product = self.product.map(|value| -value);
    }

    fn inertia_about_origin(&self) -> [f64; 9] {
        let [xx, yy, zz] = self.square;
        let [xy, xz, yz] = self.product;
        [yy + zz, -xy, -xz, -xy, xx + zz, -yz, -xz, -yz, xx + yy]
    }
}

fn mixed_product(volume: f64, a: [f64; 3], b: [f64; 3], c: [f64; 3], x: usize, y: usize) -> f64 {
    volume
        * (2.0 * (a[x] * a[y] + b[x] * b[y] + c[x] * c[y])
            + a[x] * b[y]
            + a[y] * b[x]
            + a[x] * c[y]
            + a[y] * c[x]
            + b[x] * c[y]
            + b[y] * c[x])
        / 20.0
}

fn parallel_axis(mass: f64, point: [f64; 3]) -> [f64; 9] {
    let square = dot(point, point);
    let mut result = [0.0; 9];
    for row in 0..3 {
        for column in 0..3 {
            result[row * 3 + column] =
                mass * (if row == column { square } else { 0.0 } - point[row] * point[column]);
        }
    }
    result
}

fn subtract(first: [f64; 9], second: [f64; 9]) -> [f64; 9] {
    core::array::from_fn(|index| first[index] - second[index])
}

fn add(first: [f64; 9], second: [f64; 9]) -> [f64; 9] {
    core::array::from_fn(|index| first[index] + second[index])
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
