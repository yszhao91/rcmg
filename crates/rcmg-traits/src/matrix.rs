//! 矩阵 Traits
//!
//! 提供矩阵操作的抽象接口。

use crate::vector::VectorSpace;

/// 矩阵 trait
///
/// 定义矩阵的基本操作。
///
/// # 示例
///
/// ```no_run
/// use rcmg_traits::Matrix;
///
/// fn diagonal_element<M: Matrix>(matrix: &M, index: usize) -> M::Scalar {
///     matrix.get(index, index)
/// }
/// ```
pub trait Matrix: Sized + Clone {
    /// 标量类型
    type Scalar: Copy + PartialEq;

    /// 行向量类型
    type Row: VectorSpace<Scalar = Self::Scalar>;

    /// 列向量类型
    type Column: VectorSpace<Scalar = Self::Scalar>;

    /// 行数
    fn rows(&self) -> usize;

    /// 列数
    fn cols(&self) -> usize;

    /// 获取元素
    fn get(&self, row: usize, col: usize) -> Self::Scalar;

    /// 设置元素
    fn set(&mut self, row: usize, col: usize, value: Self::Scalar);

    /// 转置
    fn transpose(&self) -> Self;

    /// 行列式
    fn determinant(&self) -> Self::Scalar;

    /// 逆矩阵
    fn inverse(&self) -> Option<Self>;
}

/// 方阵 trait
///
/// 定义方阵特有的操作。
///
/// # 示例
///
/// ```no_run
/// use rcmg_traits::SquareMatrix;
///
/// fn identity<M: SquareMatrix>() -> M {
///     M::identity()
/// }
/// ```
pub trait SquareMatrix: Matrix {
    /// 单位矩阵
    fn identity() -> Self;

    /// 迹（对角线元素之和）
    fn trace(&self) -> Self::Scalar;

    /// 是否为对角矩阵
    fn is_diagonal(&self) -> bool;

    /// 是否为对称矩阵
    fn is_symmetric(&self) -> bool;
}

#[cfg(test)]
mod tests {
    use super::*;

    // 简单的 2x2 矩阵实现用于测试
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Mat2 {
        data: [[f64; 2]; 2],
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Vec2 {
        x: f64,
        y: f64,
    }

    impl VectorSpace for Vec2 {
        type Scalar = f64;

        fn add(&self, other: &Self) -> Self {
            Vec2 {
                x: self.x + other.x,
                y: self.y + other.y,
            }
        }

        fn sub(&self, other: &Self) -> Self {
            Vec2 {
                x: self.x - other.x,
                y: self.y - other.y,
            }
        }

        fn mul(&self, scalar: Self::Scalar) -> Self {
            Vec2 {
                x: self.x * scalar,
                y: self.y * scalar,
            }
        }

        fn div(&self, scalar: Self::Scalar) -> Self {
            Vec2 {
                x: self.x / scalar,
                y: self.y / scalar,
            }
        }

        fn neg(&self) -> Self {
            Vec2 {
                x: -self.x,
                y: -self.y,
            }
        }
    }

    impl Matrix for Mat2 {
        type Scalar = f64;
        type Row = Vec2;
        type Column = Vec2;

        fn rows(&self) -> usize {
            2
        }

        fn cols(&self) -> usize {
            2
        }

        fn get(&self, row: usize, col: usize) -> Self::Scalar {
            self.data[row][col]
        }

        fn set(&mut self, row: usize, col: usize, value: Self::Scalar) {
            self.data[row][col] = value;
        }

        fn transpose(&self) -> Self {
            Mat2 {
                data: [
                    [self.data[0][0], self.data[1][0]],
                    [self.data[0][1], self.data[1][1]],
                ],
            }
        }

        fn determinant(&self) -> Self::Scalar {
            self.data[0][0] * self.data[1][1] - self.data[0][1] * self.data[1][0]
        }

        fn inverse(&self) -> Option<Self> {
            let det = self.determinant();
            if det.abs() < 1e-10 {
                return None;
            }

            Some(Mat2 {
                data: [
                    [self.data[1][1] / det, -self.data[0][1] / det],
                    [-self.data[1][0] / det, self.data[0][0] / det],
                ],
            })
        }
    }

    impl SquareMatrix for Mat2 {
        fn identity() -> Self {
            Mat2 {
                data: [[1.0, 0.0], [0.0, 1.0]],
            }
        }

        fn trace(&self) -> Self::Scalar {
            self.data[0][0] + self.data[1][1]
        }

        fn is_diagonal(&self) -> bool {
            self.data[0][1].abs() < 1e-10 && self.data[1][0].abs() < 1e-10
        }

        fn is_symmetric(&self) -> bool {
            (self.data[0][1] - self.data[1][0]).abs() < 1e-10
        }
    }

    #[test]
    fn test_matrix_basic() {
        let m = Mat2 {
            data: [[1.0, 2.0], [3.0, 4.0]],
        };

        assert_eq!(m.rows(), 2);
        assert_eq!(m.cols(), 2);
        assert_eq!(m.get(0, 0), 1.0);
        assert_eq!(m.get(1, 1), 4.0);
    }

    #[test]
    fn test_matrix_transpose() {
        let m = Mat2 {
            data: [[1.0, 2.0], [3.0, 4.0]],
        };

        let mt = m.transpose();
        assert_eq!(mt.get(0, 0), 1.0);
        assert_eq!(mt.get(0, 1), 3.0);
        assert_eq!(mt.get(1, 0), 2.0);
        assert_eq!(mt.get(1, 1), 4.0);
    }

    #[test]
    fn test_matrix_determinant() {
        let m = Mat2 {
            data: [[1.0, 2.0], [3.0, 4.0]],
        };

        assert_eq!(m.determinant(), -2.0);
    }

    #[test]
    fn test_square_matrix() {
        let identity = Mat2::identity();
        assert_eq!(identity.get(0, 0), 1.0);
        assert_eq!(identity.get(1, 1), 1.0);
        assert_eq!(identity.get(0, 1), 0.0);

        assert_eq!(identity.trace(), 2.0);
        assert!(identity.is_diagonal());
        assert!(identity.is_symmetric());
    }
}
