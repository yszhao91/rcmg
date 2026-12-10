//! 序列边界由原模块内单测验证；此处核公开流克隆与数字移位的生命周期。
use rcmg_stats::Sobol2;
#[test]
fn cloned_stream_resumes_the_identical_sequence() {
    let mut a = Sobol2::new();
    for _ in 0..127 {
        a.next();
    }
    let mut b = a.clone();
    for _ in 0..4096 {
        assert_eq!(a.next(), b.next());
    }
    assert_eq!(a.position(), 4223);
}
