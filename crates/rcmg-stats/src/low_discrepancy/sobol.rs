//! 二维未扰乱Sobol数字网，Gray码递推；方向数按Joe–Kuo生成公式（第二维x+1,m1=1）。
//! 参考[Joe–Kuo笔记](https://web.maths.unsw.edu.au/~fkuo/sobol/joe-kuo-notes.pdf)；无外部表或运行依赖。
use rcmg_core::XY;

/// 二维32位Sobol序列。输出无量纲[0,1)，以f64精确表示32位二进制小数。
///
/// 含第0点；完整2^m前缀保数字网平衡。跳点/任意长度片段不承诺该性质。
/// 数字移位为各维整数XOR，不是Owen scrambling；最多2^32点，耗尽明确返回None。
#[derive(Clone, Debug, Default)]
pub struct Sobol2 {
    index: u64,
    state: [u32; 2],
    shift: [u32; 2],
}

impl Sobol2 {
    /// 从原点开始，分配为零，后续每点常数次整数运算。
    pub fn new() -> Self {
        Self::default()
    }

    /// 从第0点开始施加固定数字移位；同一移位逐位复现。
    pub fn with_digital_shift(shift: [u32; 2]) -> Self {
        Self {
            shift,
            ..Self::default()
        }
    }

    /// 查询任意合法序号，不改变流；O(32)，超过32位序号返回None，不循环回绕。
    pub fn point(index: u64, shift: [u32; 2]) -> Option<XY<f64>> {
        let index = u32::try_from(index).ok()?;
        let gray = index ^ (index >> 1);
        let mut state = shift;
        let mut direction = [1_u32 << 31; 2];
        for bit in 0..32 {
            if gray & (1_u32 << bit) != 0 {
                state[0] ^= direction[0];
                state[1] ^= direction[1];
            }
            direction[0] >>= 1;
            direction[1] ^= direction[1] >> 1;
        }
        Some(unit(state))
    }

    /// 下一个输出的原始序号；等于2^32表示耗尽。
    pub fn position(&self) -> u64 {
        self.index
    }
}

fn unit(state: [u32; 2]) -> XY<f64> {
    const UNIT: f64 = 1.0 / 4294967296.0;
    XY::new(f64::from(state[0]) * UNIT, f64::from(state[1]) * UNIT)
}

impl Iterator for Sobol2 {
    type Item = XY<f64>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.index == 1_u64 << 32 {
            return None;
        }
        let result = unit([self.state[0] ^ self.shift[0], self.state[1] ^ self.shift[1]]);
        self.index += 1;
        if self.index < 1_u64 << 32 {
            let bit = self.index.trailing_zeros();
            self.state[0] ^= 1_u32 << (31 - bit);
            // 第二维v_j=(v_(j-1) XOR v_(j-1)>>1)；固定32项可由位公式直接求出。
            self.state[1] ^= DIRECTIONS[bit as usize];
        }
        Some(result)
    }
}
impl core::iter::FusedIterator for Sobol2 {}

const DIRECTIONS: [u32; 32] = {
    let mut values = [0; 32];
    values[0] = 1 << 31;
    let mut i = 1;
    while i < 32 {
        values[i] = values[i - 1] ^ (values[i - 1] >> 1);
        i += 1;
    }
    values
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stream_exhaustion_is_fused_without_repeating_origin() {
        let index = u64::from(u32::MAX);
        let point = Sobol2::point(index, [0, 0]).unwrap();
        let mut stream = Sobol2 {
            index,
            state: [
                (point.x * 4294967296.) as u32,
                (point.y * 4294967296.) as u32,
            ],
            shift: [0, 0],
        };
        assert_eq!(stream.next(), Some(point));
        assert_eq!(stream.position(), 1_u64 << 32);
        assert_eq!(stream.next(), None);
        assert_eq!(stream.next(), None);
    }
}
