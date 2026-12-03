//! 孔桥候选仅安排原 occurrence；排序复用 alloc 堆，不复制几何或排序内核。
use alloc::collections::BinaryHeap;
use core::cmp::{Ordering, Reverse};

use super::super::{
    PlanarPolygonVertex,
    control::{PolygonWorkError, charge},
    predicates::distance2,
};

#[derive(Clone, Copy, Debug)]
struct Candidate {
    distance: f64,
    index: usize,
}

impl PartialEq for Candidate {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Candidate {}
impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> Ordering {
        self.distance
            .total_cmp(&other.distance)
            .then_with(|| self.index.cmp(&other.index))
    }
}

pub(super) struct Candidates {
    ranked: Option<BinaryHeap<Reverse<Candidate>>>,
    next: usize,
    length: usize,
}

impl Candidates {
    /// ranked 仅由原有限 f32 数值资格授予；不改变 Metric 的材料/接触政策。
    /// 非资格不分配、不计额外工作，逐个原索引仍交给原桥正文。
    pub fn new<T, E>(
        outer: &[PlanarPolygonVertex<T>],
        point: [f64; 2],
        ranked: bool,
        work: &mut impl FnMut(usize) -> Result<(), E>,
    ) -> Result<Self, PolygonWorkError<E>> {
        let heap = if ranked {
            charge(work, outer.len())?;
            // 一次容量分配沿原 infallible 分配合同，不承诺分配器墙钟取消上限。
            // 预留全部 n 项后，逐 push 不再扩容；检查点间最多一次 O(log n) 堆调整。
            let mut heap = BinaryHeap::with_capacity(outer.len());
            for (index, vertex) in outer.iter().enumerate() {
                charge(work, 2)?;
                let distance = distance2(point, vertex.point);
                charge(work, heap_adjustment_work(heap.len() + 1))?;
                heap.push(Reverse(Candidate { distance, index }));
            }
            Some(heap)
        } else {
            None
        };
        Ok(Self {
            ranked: heap,
            next: 0,
            length: outer.len(),
        })
    }

    /// 每次堆操作之前可停止；不在排序 comparator 中吞掉 Result。
    pub fn next<E>(
        &mut self,
        work: &mut impl FnMut(usize) -> Result<(), E>,
    ) -> Result<Option<usize>, PolygonWorkError<E>> {
        if let Some(heap) = &mut self.ranked {
            if heap.is_empty() {
                return Ok(None);
            }
            charge(work, heap_adjustment_work(heap.len()))?;
            return Ok(heap.pop().map(|Reverse(candidate)| candidate.index));
        }
        if self.next == self.length {
            return Ok(None);
        }
        let index = self.next;
        self.next += 1;
        Ok(Some(index))
    }
}

// 堆层数的比较/移动保守工作项，不冒充实测比较数或机器指令数。
// push 最多上行一条路径，pop 最多下行再上行；每层各比较/移动及常数尾项。
// 层数至多 usize::BITS，加法/乘法均不会因外部 n 溢出。
fn heap_adjustment_work(length: usize) -> usize {
    4 * (usize::BITS - length.leading_zeros()) as usize + 4
}

#[cfg(test)]
#[path = "candidate_tests.rs"]
mod tests;
