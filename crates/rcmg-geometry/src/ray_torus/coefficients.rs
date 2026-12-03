//! 原始几何到精确四次系数的唯一适配，不先舍入点积或单位轴。
use super::conditioning::{ConditionedLine, max_abs, power_floor};
use rcmg_scalar::{Expansion64 as E, ExpansionArithmetic as Arithmetic, PolynomialError};

pub(super) struct ExactTorusPolynomial {
    pub coefficients: [E; 5],
    pub extent: f64,
}

impl ConditionedLine {
    pub fn polynomial(
        &self,
        arithmetic: &mut Arithmetic,
    ) -> Result<ExactTorusPolynomial, PolynomialError> {
        let origins = self.point_at(self.parameter_origin, arithmetic)?;
        let directions = self.scaled_direction();
        let axes = self.scaled_axis();
        let a0 = dot(&origins, &origins, arithmetic)?;
        let a1 = dot(&origins, &directions, arithmetic)?;
        let a1 = arithmetic.mul(&a1, &E::scalar(2.0))?;
        let a2 = dot(&directions, &directions, arithmetic)?;
        let h0 = dot(&origins, &axes, arithmetic)?;
        let h1 = dot(&directions, &axes, arithmetic)?;
        let n2 = dot(&axes, &axes, arithmetic)?;
        let major2 = arithmetic.mul(&E::scalar(self.major), &E::scalar(self.major))?;
        let minor2 = arithmetic.mul(&E::scalar(self.minor), &E::scalar(self.minor))?;
        let g0 = arithmetic.add(&a0, &major2)?;
        let g0 = arithmetic.sub(&g0, &minor2)?;
        let radius_factor = arithmetic.mul(&major2, &E::scalar(4.0))?;
        // |N|² (|P|²+R²-r²)² - 4R² (|N|²|P|²-(N·P)²)。
        // 清除单位轴分母，保持任意非零轴向及原始f32几何的精确零。
        let q0 = arithmetic.mul(&g0, &g0)?;
        let q1 = twice_product(&g0, &a1, arithmetic)?;
        let q2 = arithmetic.mul(&a1, &a1)?;
        let q2b = twice_product(&g0, &a2, arithmetic)?;
        let q2 = arithmetic.add(&q2, &q2b)?;
        let q3 = twice_product(&a1, &a2, arithmetic)?;
        let q4 = arithmetic.mul(&a2, &a2)?;
        let mut coefficients = [q0, q1, q2, q3, q4];
        let axial = [
            arithmetic.mul(&h0, &h0)?,
            twice_product(&h0, &h1, arithmetic)?,
            arithmetic.mul(&h1, &h1)?,
        ];
        let norms = [a0, a1, a2];
        for (index, coefficient) in coefficients.iter_mut().enumerate() {
            *coefficient = arithmetic.mul(coefficient, &n2)?;
            if index < 3 {
                let norm = arithmetic.mul(&norms[index], &n2)?;
                let radial = arithmetic.sub(&norm, &axial[index])?;
                let radial = arithmetic.mul(&radius_factor, &radial)?;
                *coefficient = arithmetic.sub(coefficient, &radial)?;
            }
        }
        // 任一环面点都在R+r球内。|s| |D| <= |O|+R+r；使用L1上界及
        // max|D_i|下界，每次加法向上取邻值，不把不确定包围关系判成未命中。
        let origin_bound = origins
            .iter()
            .flat_map(E::components)
            .fold(0.0_f64, |sum, c| (sum + c.abs()).next_up());
        let radius_bound = (self.major + self.minor).next_up();
        let direction_lower = max_abs(self.original_direction / self.direction_scale);
        let extent = ((origin_bound + radius_bound).next_up() / direction_lower).next_up();
        if !extent.is_finite() {
            return Err(PolynomialError::ArithmeticRange);
        }
        Ok(ExactTorusPolynomial {
            coefficients,
            extent,
        })
    }

    /// 原点、中心、方向及原始t都进入展开式；系数与输出验收共享同一坐标链。
    pub fn point_at(
        &self,
        parameter: f64,
        arithmetic: &mut Arithmetic,
    ) -> Result<[E; 3], PolynomialError> {
        let origins = self.original_origin / self.scale;
        let centers = self.center / self.scale;
        let mut point = [origins.x, origins.y, origins.z].map(E::scalar);
        let centers = [centers.x, centers.y, centers.z].map(E::scalar);
        let directions = self.scaled_direction();
        let shift = E::scalar(parameter / self.parameter_scale);
        for index in 0..3 {
            let offset = arithmetic.sub(&point[index], &centers[index])?;
            let translation = arithmetic.mul(&directions[index], &shift)?;
            point[index] = arithmetic.add(&offset, &translation)?;
        }
        Ok(point)
    }

    pub fn scaled_direction(&self) -> [E; 3] {
        let direction = self.original_direction / self.direction_scale;
        [direction.x, direction.y, direction.z].map(E::scalar)
    }

    pub fn scaled_axis(&self) -> [E; 3] {
        let axis = self.raw_axis / power_floor(max_abs(self.raw_axis));
        [axis.x, axis.y, axis.z].map(E::scalar)
    }

    /// 用精确回代区间约束f32输出，包含t0求值误差及最终加法的舍入尾数。
    pub fn parameter_error(
        &self,
        parameter: f32,
        lower: f64,
        upper: f64,
        arithmetic: &mut Arithmetic,
    ) -> Result<f64, PolynomialError> {
        let mut error = 0.0_f64;
        for bound in [lower, upper] {
            let scaled = arithmetic.mul(&E::scalar(bound), &E::scalar(self.parameter_scale))?;
            let mapped = arithmetic.add(&scaled, &E::scalar(self.parameter_origin))?;
            let difference = arithmetic.sub(&mapped, &E::scalar(f64::from(parameter)))?;
            let bound = difference
                .components()
                .iter()
                .fold(0.0_f64, |sum, c| (sum + c.abs()).next_up());
            error = error.max(bound);
        }
        Ok(error)
    }
}

impl ExactTorusPolynomial {
    pub fn evaluation_scale(&self, parameter: f64) -> f64 {
        self.coefficients
            .iter()
            .rev()
            .fold(0.0, |value, coefficient| {
                value * parameter.abs()
                    + coefficient
                        .components()
                        .iter()
                        .map(|c| c.abs())
                        .sum::<f64>()
            })
            .max(1.0)
    }
}

pub(super) fn dot(
    a: &[E; 3],
    b: &[E; 3],
    arithmetic: &mut Arithmetic,
) -> Result<E, PolynomialError> {
    let mut sum = E::scalar(0.0);
    for (a, b) in a.iter().zip(b) {
        let product = arithmetic.mul(a, b)?;
        sum = arithmetic.add(&sum, &product)?;
    }
    Ok(sum)
}

fn twice_product(a: &E, b: &E, arithmetic: &mut Arithmetic) -> Result<E, PolynomialError> {
    let product = arithmetic.mul(a, b)?;
    arithmetic.mul(&product, &E::scalar(2.0))
}
