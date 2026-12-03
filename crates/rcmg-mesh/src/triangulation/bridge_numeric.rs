//! 孔桥距离剪枝的数值资格；与Metric/严格边界的材料、接触政策分离。

/// 原规范化逐点累计资格，不再扫描或持有另一份几何数据。
pub(super) struct BridgeNumericQualification {
    exact_f32: bool,
    maximum_ring_vertices: Option<usize>,
}

impl Default for BridgeNumericQualification {
    fn default() -> Self {
        Self {
            exact_f32: true,
            maximum_ring_vertices: Some(0),
        }
    }
}

impl BridgeNumericQualification {
    pub fn observe_point(&mut self, point: [f64; 2]) {
        self.exact_f32 = self.exact_f32
            && point
                .into_iter()
                .all(|value| value.is_finite() && f64::from(value as f32) == value);
    }

    pub fn observe_ring(&mut self, vertices: usize) {
        self.maximum_ring_vertices = self
            .maximum_ring_vertices
            .and_then(|count| count.checked_add(vertices));
    }

    pub fn include_bridge_copies(&mut self, holes: usize) {
        self.maximum_ring_vertices = holes
            .checked_mul(2)
            .and_then(|copies| self.maximum_ring_vertices?.checked_add(copies));
    }

    pub fn permits_distance_pruning(&self) -> bool {
        // finite-f32端点之差<2^129，平方和<2^259；非零平方>=2^-298，f64无溢出。
        // visible的中点不一定能精确转回f32，但其最低位>=-150、幅度<2^128。
        // 公共orient2d归一化后最低位>=-277，二阶展开预算>=-554，高于-960门槛；
        // 因此扇区、交边及中点绕数不会因跳过更远候选而藏起数值域错误。
        // 最长拼桥环包含所有原顶点和每孔两个复制点，限制到i64保证绕数不溢出。
        self.exact_f32
            && self
                .maximum_ring_vertices
                .is_some_and(|count| count as u128 <= i64::MAX as u128)
    }

    /// 仅测试可关闭优化，用同一桥正文保留原全扫描作为输出/工作量参考。
    #[cfg(test)]
    pub fn disable_for_test(&mut self) {
        self.exact_f32 = false;
    }
}
