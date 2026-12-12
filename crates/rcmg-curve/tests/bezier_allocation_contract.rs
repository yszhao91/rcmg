//! 常用低阶Bezier求值不得为临时控制多边形逐点分配堆内存。
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
    hint::black_box,
};

thread_local! {
    static TRACK: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}
struct CountingAllocator;
fn record() {
    if TRACK.try_with(Cell::get).unwrap_or(false) {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
    }
}
// 安全：只计当前测试线程的分配次数；原Layout、指针及所有权完整转交System。
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record();
        // 安全：调用者提供的合法Layout原样传入系统分配器。
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // 安全：指针及Layout来自同一System分配器，不改变释放合同。
        unsafe { System.dealloc(pointer, layout) }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        record();
        // 安全：原指针、Layout与新大小均遵循GlobalAlloc调用合同。
        unsafe { System.realloc(pointer, layout, size) }
    }
}
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

#[test]
fn low_degree_f32_and_f64_evaluation_has_no_temporary_heap_allocations() {
    for count in 2..=4 {
        let curve = ParametricCurve::Bezier {
            control_points: (0..count)
                .map(|i| XYZ::new(i as f64, (i * i) as f64, 0.))
                .collect(),
        };
        let f32_curve = curve.map_scalar(|v| *v as f32);
        ALLOCATIONS.set(0);
        TRACK.set(true);
        for i in 0..257 {
            let t = i as f64 / 256.;
            black_box(curve.jet(black_box(t)));
            black_box(curve.point_at(black_box(t)));
            black_box(f32_curve.jet(black_box(t as f32)));
            black_box(f32_curve.point_at(black_box(t as f32)));
        }
        TRACK.set(false);
        assert_eq!(ALLOCATIONS.get(), 0, "degree {}", count - 1);
    }
}
