//! 已配准的两张高度面在水平投影内分开求挖方与填方。单位固定为米制。
use super::validation::Work;
use super::{MeshMeasureError as Error, MeshMeasureOptions, MeshMeasureWorkError as Failure};
use rcmg_core::FloatScalar;

/// 两个高度面共用的局部 XZ 格网。列沿 X，行沿 Z，每格对角线从右上到左下
/// （从 (x+1,z) 到 (x,z+1)）。仅适用于同配准、单值和相同三角剖分的土面。
#[derive(Clone, Copy, Debug)]
pub enum EarthworkGrid<'a> {
    /// 规则采样，尺寸为整幅格网的水平跨度，单位 m。
    Uniform {
        /// X、Z 两轴的采样点数，均至少为 2。
        samples: [usize; 2],
        /// X、Z 方向的有限正跨度，单位 m。
        span_m: [f64; 2],
    },
    /// 共享不等距正交轴，坐标单位 m，所选区域内须严格递增。
    Rectilinear {
        /// 各列横坐标。
        x_m: &'a [f64],
        /// 各行纵坐标。
        z_m: &'a [f64],
    },
}

/// 原地几何体积，不含松胀、压实与材料损耗。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct HeightfieldEarthwork {
    /// 现状高于设计的体积，m³。
    pub cut_m3: f64,
    /// 设计高于现状的体积，m³。
    pub fill_m3: f64,
}

impl EarthworkGrid<'_> {
    /// 对比行优先的现状和设计采样，只读所选格元。高度乘以有限正数
    /// `height_scale_m` 后为 m，已是米时传 1。范围为含端点的格点
    /// [xmin,zmin,xmax,zmax]。两个数组各须覆盖整个格网，外部保证配准。
    pub fn measure<T: FloatScalar + Into<f64>>(
        self,
        existing: &[T],
        design: &[T],
        height_scale_m: f64,
        bounds: [usize; 4],
        options: MeshMeasureOptions,
    ) -> Result<HeightfieldEarthwork, Error> {
        super::integration::unwrap_infallible(self.measure_with_work(
            existing,
            design,
            height_scale_m,
            bounds,
            options,
            || Ok(()),
        ))
    }

    /// 与 `measure` 相同，容量按单张完整格网的顶点数、选区三角形数计。
    /// 每格含两张面四角的校验及两片积分，回调计一次工作，取消保留原错误。
    /// 不分配临时格网，无部分结果。非有限顶点携原行优先下标。
    pub fn measure_with_work<T: FloatScalar + Into<f64>, E>(
        self,
        existing: &[T],
        design: &[T],
        height_scale_m: f64,
        bounds: [usize; 4],
        options: MeshMeasureOptions,
        call: impl FnMut() -> Result<(), E>,
    ) -> Result<HeightfieldEarthwork, Failure<E>> {
        let [width, height] = match self {
            Self::Uniform { samples, .. } => samples,
            Self::Rectilinear { x_m, z_m } => [x_m.len(), z_m.len()],
        };
        let [xmin, zmin, xmax, zmax] = bounds;
        let count = width
            .checked_mul(height)
            .ok_or(Failure::Measure(Error::InputBudget))?;
        if existing.len() != count
            || design.len() != count
            || xmin >= xmax
            || zmin >= zmax
            || xmax >= width
            || zmax >= height
            || !height_scale_m.is_finite()
            || height_scale_m <= 0.0
        {
            return Err(Failure::Measure(Error::InvalidOptions));
        }
        // 范围已验证，两边长度的乘积不会超过 count。
        let cells = (xmax - xmin) * (zmax - zmin);
        if count > options.maximum_vertices || cells > options.maximum_triangles / 2 {
            return Err(Failure::Measure(Error::InputBudget));
        }
        if cells > options.maximum_work {
            return Err(Failure::Measure(Error::WorkBudget));
        }
        let mut work = Work::new(call, options.maximum_work);
        let mut cut = Sum::default();
        let mut fill = Sum::default();
        let delta = |i: usize| {
            let a: f64 = existing[i].into();
            let b: f64 = design[i].into();
            if !a.is_finite() || !b.is_finite() {
                return Err(Failure::Measure(Error::NonFiniteVertex(i)));
            }
            let d = (b - a) * height_scale_m;
            if !d.is_finite() || (d == 0.0 && a != b) {
                return Err(Failure::Measure(Error::NumericalRange));
            }
            Ok(d)
        };
        for z in zmin..zmax {
            let dz = self.step(1, z).map_err(Failure::Measure)?;
            for x in xmin..xmax {
                work.tick()?;
                let area = self.step(0, x).map_err(Failure::Measure)? * dz * 0.5;
                if !area.is_finite() || area <= 0.0 {
                    return Err(Failure::Measure(Error::NumericalRange));
                }
                let i = z * width + x;
                let [a, b, c, d] = [
                    delta(i)?,
                    delta(i + 1)?,
                    delta(i + width)?,
                    delta(i + width + 1)?,
                ];
                for mut h in [[a, b, c], [d, c, b]] {
                    h.sort_unstable_by(f64::total_cmp);
                    let [low, mid, high] = h;
                    if high > 0.0 {
                        fill.add(area * positive_mean(low, mid, high))
                            .map_err(Failure::Measure)?;
                    }
                    if low < 0.0 {
                        cut.add(area * positive_mean(-high, -mid, -low))
                            .map_err(Failure::Measure)?;
                    }
                }
            }
        }
        Ok(HeightfieldEarthwork {
            cut_m3: cut.total,
            fill_m3: fill.total,
        })
    }

    fn step(self, axis: usize, i: usize) -> Result<f64, Error> {
        let d = match self {
            Self::Uniform { samples, span_m } => span_m[axis] / (samples[axis] - 1) as f64,
            Self::Rectilinear { x_m, z_m } => {
                let v = if axis == 0 { x_m } else { z_m };
                v[i + 1] - v[i]
            }
        };
        if !d.is_finite() || d <= 0.0 {
            Err(Error::InvalidOptions)
        } else {
            Ok(d)
        }
    }
}

/// 补偿累加以减少大面积格网中微小体积被舍去的影响。
#[derive(Default)]
struct Sum {
    total: f64,
    correction: f64,
}
impl Sum {
    fn add(&mut self, volume: f64) -> Result<(), Error> {
        let adjusted = volume - self.correction;
        let next = self.total + adjusted;
        if volume <= 0.0 || !next.is_finite() {
            return Err(Error::NumericalRange);
        }
        self.correction = (next - self.total) - adjusted;
        self.total = next;
        Ok(())
    }
}

/// 正顶点到零线的比例，先缩放避免两个大异号高度相减溢出。
fn fraction(positive: f64, negative: f64) -> f64 {
    let scale = positive.max(-negative);
    (positive / scale) / ((positive / scale) - (negative / scale))
}

/// 已排序三顶点的正部在整个线性三角片上的均值。单独积分两侧，
/// 避免从很大的净量中相减求很小的挖方或填方。
fn positive_mean(low: f64, mid: f64, high: f64) -> f64 {
    if low >= 0.0 {
        return high * ((low / high + mid / high + 1.0) / 3.0);
    }
    let first = fraction(high, low);
    if mid <= 0.0 {
        return high * (first * fraction(high, mid) / 3.0);
    }
    // 两个正顶点，沿对角线拆开零线上方的四边形。
    let second = fraction(mid, low) * fraction(-low, -high);
    let ratio = mid / high;
    high * ((first * (ratio + 1.0) + second * ratio) / 3.0)
}
