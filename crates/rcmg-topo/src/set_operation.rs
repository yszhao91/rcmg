//! 二维材料域与三维几何布尔共用的集合操作数据；不持有几何或执行策略。
/// 布尔运算类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BooleanOp {
    /// 并集（A ∪ B）
    Union,
    /// 交集（A ∩ B）
    Intersection,
    /// 差集（A - B）
    Difference,
    /// 对称差（A ⊕ B）
    SymmetricDifference,
}

#[cfg(test)]
mod tests {
    use super::BooleanOp;
    #[test]
    fn test_boolean_op_types() {
        assert_eq!(BooleanOp::Union, BooleanOp::Union);
        assert_ne!(BooleanOp::Union, BooleanOp::Intersection);
    }

    #[test]
    fn test_boolean_op_all_variants() {
        let ops = [
            BooleanOp::Union,
            BooleanOp::Intersection,
            BooleanOp::Difference,
            BooleanOp::SymmetricDifference,
        ];
        for (i, op1) in ops.iter().enumerate() {
            for (j, op2) in ops.iter().enumerate() {
                if i == j {
                    assert_eq!(op1, op2);
                } else {
                    assert_ne!(op1, op2);
                }
            }
        }
    }

    #[test]
    fn test_boolean_op_clone() {
        let op = BooleanOp::Union;
        let cloned = op;
        assert_eq!(op, cloned);
    }
}
