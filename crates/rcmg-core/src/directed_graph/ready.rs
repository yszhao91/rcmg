//! 只管理就绪节点的标准容器策略，不拥有图或业务状态。

use alloc::{
    collections::{BTreeSet, VecDeque},
    vec::Vec,
};

/// 拓扑排序的就绪策略。push/pop必须配对，clear后不得保留旧节点。
pub trait ReadyQueue<N> {
    /// 清空旧查询状态；允许保留容器容量。
    fn clear(&mut self);
    /// 登记刚变为就绪的节点。
    fn push(&mut self, node: N);
    /// 根据策略取出一个就绪节点。
    fn pop(&mut self) -> Option<N>;
}

impl<N: Ord> ReadyQueue<N> for BTreeSet<N> {
    fn clear(&mut self) {
        BTreeSet::clear(self);
    }
    fn push(&mut self, node: N) {
        self.insert(node);
    }
    fn pop(&mut self) -> Option<N> {
        self.pop_first()
    }
}

impl<N> ReadyQueue<N> for VecDeque<N> {
    fn clear(&mut self) {
        VecDeque::clear(self);
    }
    fn push(&mut self, node: N) {
        self.push_back(node);
    }
    fn pop(&mut self) -> Option<N> {
        self.pop_front()
    }
}

impl<N> ReadyQueue<N> for Vec<N> {
    fn clear(&mut self) {
        Vec::clear(self);
    }
    fn push(&mut self, node: N) {
        Vec::push(self, node);
    }
    fn pop(&mut self) -> Option<N> {
        Vec::pop(self)
    }
}
