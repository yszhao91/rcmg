//! 高级数学示例
//!
//! 演示 RCMG 的高级数学功能：
//! - SVD 分解（奇异值分解）
//! - 特征值求解
//! - LU 分解求解线性方程组

use rcmg_core::{Mat3, XYZ};
use rcmg_linalg::{Eigen3, LUDecomposition3, SVD3};

fn main() {
    println!("=== RCMG 高级数学示例 ===\n");

    // 示例 1: SVD 分解
    svd_decomposition();

    // 示例 2: 特征值求解
    eigenvalue_decomposition();

    // 示例 3: 线性方程组求解
    linear_system_solve();
}

/// 示例 1: SVD 分解
fn svd_decomposition() {
    println!("--- 示例 1: SVD 分解 ---");

    // 创建一个 3x3 矩阵
    let matrix = Mat3::from_cols(
        XYZ::new(3.0, 2.0, 2.0),
        XYZ::new(2.0, 3.0, -2.0),
        XYZ::new(4.0, -2.0, 3.0),
    );

    println!("原始矩阵:");
    print_mat3(&matrix);

    // 计算 SVD 分解
    if let Some(svd) = SVD3::decompose(matrix, 100, 1e-6) {
        println!("\n奇异值:");
        println!("  σ1 = {:.6}", svd.singular_values.x);
        println!("  σ2 = {:.6}", svd.singular_values.y);
        println!("  σ3 = {:.6}", svd.singular_values.z);

        println!("\n左奇异向量矩阵 U:");
        print_mat3(&svd.u);

        println!("\n右奇异向量矩阵 V:");
        print_mat3(&svd.v);

        // 计算矩阵的秩
        let rank = svd.rank(1e-6);
        println!("\n矩阵的秩: {}", rank);

        // 计算伪逆
        let pseudo_inverse = svd.pseudo_inverse(1e-6);
        println!("\n伪逆矩阵:");
        print_mat3(&pseudo_inverse);
    } else {
        println!("\nSVD 分解失败");
    }

    println!();
}

/// 示例 2: 特征值求解
fn eigenvalue_decomposition() {
    println!("--- 示例 2: 特征值求解 ---");

    // 创建一个对称矩阵（保证实特征值）
    let matrix = Mat3::from_cols(
        XYZ::new(4.0, 1.0, 1.0),
        XYZ::new(1.0, 4.0, 1.0),
        XYZ::new(1.0, 1.0, 4.0),
    );

    println!("原始矩阵 (对称矩阵):");
    print_mat3(&matrix);

    // 计算特征值和特征向量
    let eigen = Eigen3::new_symmetric(matrix, 100, 1e-6);

    println!("\n特征值:");
    println!("  λ1 = {:.6}", eigen.eigenvalues.x);
    println!("  λ2 = {:.6}", eigen.eigenvalues.y);
    println!("  λ3 = {:.6}", eigen.eigenvalues.z);

    println!("\n特征向量矩阵:");
    print_mat3(&eigen.eigenvectors);

    // 验证：A * v = λ * v
    println!("\n验证特征值和特征向量:");

    // 第一个特征向量（x_axis）
    let v1 = eigen.eigenvectors.x_axis;
    let lambda1 = eigen.eigenvalues.x;
    let av1 = matrix * v1;
    let lambda_v1 = v1 * lambda1;
    println!("  特征值 λ1 = {:.6}", lambda1);
    println!("    A * v1: [{:.4}, {:.4}, {:.4}]", av1.x, av1.y, av1.z);
    println!(
        "    λ1 * v1: [{:.4}, {:.4}, {:.4}]",
        lambda_v1.x, lambda_v1.y, lambda_v1.z
    );
    println!("    误差: {:.6e}", (av1 - lambda_v1).length());

    // 第二个特征向量（y_axis）
    let v2 = eigen.eigenvectors.y_axis;
    let lambda2 = eigen.eigenvalues.y;
    let av2 = matrix * v2;
    let lambda_v2 = v2 * lambda2;
    println!("  特征值 λ2 = {:.6}", lambda2);
    println!("    A * v2: [{:.4}, {:.4}, {:.4}]", av2.x, av2.y, av2.z);
    println!(
        "    λ2 * v2: [{:.4}, {:.4}, {:.4}]",
        lambda_v2.x, lambda_v2.y, lambda_v2.z
    );
    println!("    误差: {:.6e}", (av2 - lambda_v2).length());

    // 第三个特征向量（z_axis）
    let v3 = eigen.eigenvectors.z_axis;
    let lambda3 = eigen.eigenvalues.z;
    let av3 = matrix * v3;
    let lambda_v3 = v3 * lambda3;
    println!("  特征值 λ3 = {:.6}", lambda3);
    println!("    A * v3: [{:.4}, {:.4}, {:.4}]", av3.x, av3.y, av3.z);
    println!(
        "    λ3 * v3: [{:.4}, {:.4}, {:.4}]",
        lambda_v3.x, lambda_v3.y, lambda_v3.z
    );
    println!("    误差: {:.6e}", (av3 - lambda_v3).length());

    println!();
}

/// 示例 3: 线性方程组求解
fn linear_system_solve() {
    println!("--- 示例 3: 线性方程组求解 ---");

    // 求解线性方程组 A * x = b
    // 3x + 2y + 2z = 10
    // 2x + 3y - 2z = 5
    // 4x - 2y + 3z = 7

    let a = Mat3::from_cols(
        XYZ::new(3.0, 2.0, 4.0),
        XYZ::new(2.0, 3.0, -2.0),
        XYZ::new(2.0, -2.0, 3.0),
    );

    let b = XYZ::new(10.0, 5.0, 7.0);

    println!("系数矩阵 A:");
    print_mat3(&a);

    println!("\n右侧向量 b:");
    println!("  [{:.1}, {:.1}, {:.1}]", b.x, b.y, b.z);

    // 使用 LU 分解求解
    if let Some(lu) = LUDecomposition3::decompose(a) {
        let x = lu.solve(b);

        println!("\n解向量 x:");
        println!("  x = {:.6}", x.x);
        println!("  y = {:.6}", x.y);
        println!("  z = {:.6}", x.z);

        // 验证：A * x = b
        let ax = a * x;
        println!("\n验证 A * x:");
        println!("  [{:.6}, {:.6}, {:.6}]", ax.x, ax.y, ax.z);

        println!("\n误差:");
        let error = (ax - b).length();
        println!("  ||A*x - b|| = {:.6e}", error);
    } else {
        println!("\nLU 分解失败（矩阵可能奇异）");
    }

    println!();
}

// 辅助函数：打印 3x3 矩阵（列主序）
fn print_mat3(m: &Mat3<f32>) {
    // Mat3 是列主序，需要转置后按行打印
    println!(
        "  [{:8.4}, {:8.4}, {:8.4}]",
        m.x_axis.x, m.y_axis.x, m.z_axis.x
    );
    println!(
        "  [{:8.4}, {:8.4}, {:8.4}]",
        m.x_axis.y, m.y_axis.y, m.z_axis.y
    );
    println!(
        "  [{:8.4}, {:8.4}, {:8.4}]",
        m.x_axis.z, m.y_axis.z, m.z_axis.z
    );
}
