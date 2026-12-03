use super::*;

#[test]
fn test_sizes() {
    // 紧凑布局
    assert_eq!(core::mem::size_of::<XY>(), 8);
    assert_eq!(core::mem::size_of::<XYZ>(), 12);
    assert_eq!(core::mem::size_of::<XYZW>(), 16);

    // 对齐布局
    assert_eq!(core::mem::size_of::<XYA>(), 16);
    assert_eq!(core::mem::align_of::<XYA>(), 16);
    assert_eq!(core::mem::size_of::<XYZA>(), 16);
    assert_eq!(core::mem::align_of::<XYZA>(), 16);
}
