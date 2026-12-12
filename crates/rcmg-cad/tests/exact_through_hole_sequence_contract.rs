//! 不同物理尺度、双方向的完整八孔回归；共享原始夹具，不复制算法。
#[path = "support/eight_hole_sequence.rs"]
mod corpus;
use corpus::perforate;

#[test]
fn eight_through_holes_from_positive_side() {
    perforate(-1.0, 1.0);
}

#[test]
fn eight_through_holes_from_negative_side() {
    perforate(1.0, 1.0);
}

#[test]
fn metric_130mm_plate_eight_holes_from_positive_side() {
    // 所有输入仍为m：130mm×110mm×6mm；几何容差仍1μm，不随scale放宽。
    perforate(-1.0, 0.001);
}

#[test]
fn metric_130mm_plate_eight_holes_from_negative_side() {
    perforate(1.0, 0.001);
}
