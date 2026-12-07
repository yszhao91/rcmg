//! 多项式Bezier的原控制网单调投影证书；不从采样近点推自交或单射。
use rcmg_core::XYZ;

/// 按所给f32系数的数学Bezier曲线，返回可严格证明单调的原坐标轴（0=x、1=y、2=z），覆盖完整原生`[0,1]`及任一子域。
///
/// 有限控制点某坐标弱单调且非恒时，导数Bernstein系数全同号且至少一个严格；
/// Bernstein基在0<t<1严格正，因此该坐标严格单调，原曲线单射（允许端点导数零）。
/// 不减控制点坐标、不计算导数或容差，不受f32差值下溢/采样求值plateau影响。
/// None仅表示此充分条件未获证（含非法/常量/回折）；不能宣称曲线自交或不合法。
/// 仅适用于多项式Bezier，不能未经权重/节点资格用于有理曲线或B-Spline。
/// O(n)借用扫描、O(1)空间，无分配、不改变几何/参数；控制点长度预算由调用者管理。
pub fn monotone_coordinate(controls: &[XYZ<f32>]) -> Option<usize> {
    if controls.len() < 2
        || controls
            .iter()
            .any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite())
    {
        return None;
    }
    [0, 1, 2].into_iter().find(|&axis| {
        let coordinate = |p: XYZ<f32>| [p.x, p.y, p.z][axis];
        let mut increasing = true;
        let mut decreasing = true;
        let mut strict = false;
        for pair in controls.windows(2) {
            let a = coordinate(pair[0]);
            let b = coordinate(pair[1]);
            increasing &= a <= b;
            decreasing &= a >= b;
            strict |= a != b;
        }
        strict && (increasing || decreasing)
    })
}
#[cfg(test)]
mod tests;
