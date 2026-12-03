//! 活动支撑上的有理齐次累加，位置和jet共享完全相同的0阶计算顺序。
use super::{NurbsSurfaceDifferentialError as Error, NurbsSurfaceJet, basis::Basis};
use crate::NurbsSurface;
use rcmg_core::XYZ;
#[derive(Clone, Copy, Default)]
struct Homogeneous {
    point: XYZ<f64>,
    weight: f64,
}
fn accumulate(
    s: &NurbsSurface,
    u: f32,
    v: f32,
    order: usize,
) -> Result<[[Homogeneous; 3]; 3], Error> {
    let nu = s.control_points.len();
    let nv = s.control_points.first().map_or(0, |r| r.len());
    let ub = Basis::new(u, s.u_degree, &s.u_knots, nu, order)?;
    let vb = Basis::new(v, s.v_degree, &s.v_knots, nv, order)?;
    // f32作者值提升到f64后按活动权重最大值归一化，不让权重单位制造0分母。
    let mut scale = 0.0_f64;
    for i in ub.first..=ub.first + s.u_degree {
        for j in vb.first..=vb.first + s.v_degree {
            let weight = *s
                .weights
                .get(i)
                .and_then(|row| row.get(j))
                .ok_or(Error::InvalidLayout)?;
            if !weight.is_finite() || weight <= 0.0 {
                return Err(Error::NonFiniteData);
            }
            scale = scale.max(f64::from(weight));
        }
    }
    let mut h = [[Homogeneous::default(); 3]; 3];
    for i in 0..=s.u_degree {
        for j in 0..=s.v_degree {
            let p = s
                .control_points
                .get(ub.first + i)
                .and_then(|r| r.get(vb.first + j))
                .ok_or(Error::InvalidLayout)?;
            if !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite() {
                return Err(Error::NonFiniteData);
            }
            let weight = f64::from(s.weights[ub.first + i][vb.first + j]) / scale;
            let p = XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z));
            for (a, row) in h.iter_mut().enumerate().take(order + 1) {
                for (b, value) in row.iter_mut().enumerate().take(order + 1) {
                    let factor = weight * ub.values[a][i] * vb.values[b][j];
                    value.point += p * factor;
                    value.weight += factor;
                }
            }
        }
    }
    if !h[0][0].weight.is_finite() || h[0][0].weight == 0.0 {
        return Err(Error::DegenerateWeight);
    }
    Ok(h)
}
pub(crate) fn point(s: &NurbsSurface, u: f32, v: f32) -> Result<XYZ<f32>, Error> {
    let h = accumulate(s, u, v, 0)?;
    encode(h[0][0].point / h[0][0].weight)
}
pub(super) fn jet(s: &NurbsSurface, u: f32, v: f32) -> Result<NurbsSurfaceJet<f64>, Error> {
    let h = accumulate(s, u, v, 2)?;
    let w = h[0][0].weight;
    let p = h[0][0].point / w;
    let du = (h[1][0].point - p * h[1][0].weight) / w;
    let dv = (h[0][1].point - p * h[0][1].weight) / w;
    let duu = (h[2][0].point - du * (2.0 * h[1][0].weight) - p * h[2][0].weight) / w;
    let duv = (h[1][1].point - dv * h[1][0].weight - du * h[0][1].weight - p * h[1][1].weight) / w;
    let dvv = (h[0][2].point - dv * (2.0 * h[0][1].weight) - p * h[0][2].weight) / w;
    if [p, du, dv, duu, duv, dvv].into_iter().any(|value| {
        [value.x, value.y, value.z]
            .into_iter()
            .any(|x| !x.is_finite())
    }) {
        return Err(Error::NonFiniteData);
    }
    // 法向资格无长度单位；先各自归一化再叉积，避免小面面积平方下溢。
    let normal = unit(unit(du)?.cross(unit(dv)?))?;
    Ok(NurbsSurfaceJet {
        point: p,
        derivative_u: du,
        derivative_v: dv,
        derivative_uu: duu,
        derivative_uv: duv,
        derivative_vv: dvv,
        normal,
    })
}
/// 仅公开f32边界窄化；宽精度消费者不经过窄化后再扩宽。
pub(super) fn narrow_jet(jet: NurbsSurfaceJet<f64>) -> Result<NurbsSurfaceJet, Error> {
    Ok(NurbsSurfaceJet {
        point: encode(jet.point)?,
        derivative_u: encode(jet.derivative_u)?,
        derivative_v: encode(jet.derivative_v)?,
        derivative_uu: encode(jet.derivative_uu)?,
        derivative_uv: encode(jet.derivative_uv)?,
        derivative_vv: encode(jet.derivative_vv)?,
        normal: encode(jet.normal)?,
    })
}
fn unit(v: XYZ<f64>) -> Result<XYZ<f64>, Error> {
    let scale = v.x.abs().max(v.y.abs()).max(v.z.abs());
    if !scale.is_finite() || scale == 0.0 {
        return Err(Error::SingularFrame);
    }
    let v = v / scale;
    let length = v.length();
    if !length.is_finite() || length == 0.0 {
        return Err(Error::SingularFrame);
    }
    Ok(v / length)
}
pub(super) fn encode(v: XYZ<f64>) -> Result<XYZ<f32>, Error> {
    let result = XYZ::new(v.x as f32, v.y as f32, v.z as f32);
    if [(v.x, result.x), (v.y, result.y), (v.z, result.z)]
        .into_iter()
        .any(|(input, output)| !output.is_finite() || (input != 0.0 && output == 0.0))
    {
        return Err(Error::NonFiniteData);
    }
    Ok(result)
}
