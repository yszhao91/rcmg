//! 仅此性能示例统计System请求分配；不是进程RSS，也不进入算法公共实现。
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::time::Instant;
static CALLS: AtomicU64 = AtomicU64::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
pub(super) struct CountingAllocator;
fn allocated(bytes: usize) {
    let live = LIVE.fetch_add(bytes, Relaxed) + bytes;
    PEAK.fetch_max(live, Relaxed);
}
// SAFETY: 分配/释放始终把调用方原指针和Layout交给同一System；只旁路统计成功请求，
// 不改对齐、字节或所有权。Relaxed原子不分配，不在分配器中递归使用堆。
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: 原Layout满足GlobalAlloc调用合同，直接委托System。
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            CALLS.fetch_add(1, Relaxed);
            allocated(layout.size());
        }
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Relaxed);
        // SAFETY: 原指针/布局来自同一System且由调用方保证有效。
        unsafe { System.dealloc(pointer, layout) };
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: 完整转发有效原指针、布局和新长度；失败保留原分配统计。
        let next = unsafe { System.realloc(pointer, layout, new_size) };
        if !next.is_null() {
            CALLS.fetch_add(1, Relaxed);
            if new_size >= layout.size() {
                allocated(new_size - layout.size());
            } else {
                LIVE.fetch_sub(layout.size() - new_size, Relaxed);
            }
        }
        next
    }
}
pub(super) struct Stamp {
    start: Instant,
    calls: u64,
    live: usize,
}
pub(super) struct Metric {
    pub ms: f64,
    pub allocations: u64,
    pub peak_extra_bytes: usize,
    pub retained_bytes: usize,
}
impl Stamp {
    pub fn start() -> Self {
        let live = LIVE.load(Relaxed);
        PEAK.store(live, Relaxed);
        Self {
            start: Instant::now(),
            calls: CALLS.load(Relaxed),
            live,
        }
    }
    pub fn finish(self) -> Metric {
        Metric {
            ms: self.start.elapsed().as_secs_f64() * 1000.,
            allocations: CALLS.load(Relaxed) - self.calls,
            peak_extra_bytes: PEAK.load(Relaxed).saturating_sub(self.live),
            retained_bytes: LIVE.load(Relaxed).saturating_sub(self.live),
        }
    }
}
impl Metric {
    pub fn json(&self) -> String {
        format!(
            "{{\"ms\":{},\"allocation_calls\":{},\"peak_extra_requested_bytes\":{},\"retained_requested_bytes\":{}}}",
            self.ms, self.allocations, self.peak_extra_bytes, self.retained_bytes
        )
    }
}
