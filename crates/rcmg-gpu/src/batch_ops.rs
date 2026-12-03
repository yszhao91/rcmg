//! 批量计算操作
//!
//! 提供高级批量计算 API

#[cfg(feature = "wgpu-backend")]
use crate::wgpu_impl::WgpuDevice;

#[cfg(feature = "wgpu-backend")]
use crate::kernels::*;

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// 批量矩阵乘法结果
pub struct BatchMatmulResult {
    /// 结果数据
    pub data: Vec<f32>,
    /// 批次大小
    pub batch_size: usize,
    /// 结果矩阵行数
    pub rows: usize,
    /// 结果矩阵列数
    pub cols: usize,
}

/// 批量矩阵乘法
///
/// 计算批量矩阵乘法：`C[i] = A[i] * B[i]`
///
/// # 参数
/// - `a_matrices`: 输入矩阵 A（batch_size 个 M x K 矩阵）
/// - `b_matrices`: 输入矩阵 B（batch_size 个 K x N 矩阵）
/// - `batch_size`: 批次大小
/// - `m`: A 矩阵行数
/// - `k`: A 矩阵列数 / B 矩阵行数
/// - `n`: B 矩阵列数
///
/// # 返回
/// 批量矩阵乘法结果
///
/// # 示例
///
/// ```no_run
/// use rcmg_gpu::batch_ops::batch_matmul_cpu;
///
/// // 2 个 2x3 矩阵乘以 2 个 3x2 矩阵
/// let a = vec![
///     1.0, 2.0, 3.0,  // A[0]
///     4.0, 5.0, 6.0,
///     1.0, 1.0, 1.0,  // A[1]
///     1.0, 1.0, 1.0,
/// ];
/// let b = vec![
///     1.0, 0.0,  // B[0]
///     0.0, 1.0,
///     1.0, 1.0,
///     2.0, 0.0,  // B[1]
///     0.0, 2.0,
///     1.0, 1.0,
/// ];
///
/// let result = batch_matmul_cpu(&a, &b, 2, 2, 3, 2);
/// assert_eq!(result.batch_size, 2);
/// assert_eq!(result.rows, 2);
/// assert_eq!(result.cols, 2);
/// ```
pub fn batch_matmul_cpu(
    a_matrices: &[f32],
    b_matrices: &[f32],
    batch_size: usize,
    m: usize,
    k: usize,
    n: usize,
) -> BatchMatmulResult {
    #[cfg(not(feature = "std"))]
    use alloc::vec;

    let mut result = vec![0.0; batch_size * m * n];

    for batch in 0..batch_size {
        let a_offset = batch * m * k;
        let b_offset = batch * k * n;
        let c_offset = batch * m * n;

        for i in 0..m {
            for j in 0..n {
                let mut sum = 0.0;
                for p in 0..k {
                    sum += a_matrices[a_offset + i * k + p] * b_matrices[b_offset + p * n + j];
                }
                result[c_offset + i * n + j] = sum;
            }
        }
    }

    BatchMatmulResult {
        data: result,
        batch_size,
        rows: m,
        cols: n,
    }
}

/// GPU 批量矩阵乘法
///
/// 使用 GPU 加速的批量矩阵乘法
///
/// # 参数
/// - `device`: WGPU 设备
/// - `a_matrices`: 输入矩阵 A
/// - `b_matrices`: 输入矩阵 B
/// - `batch_size`: 批次大小
/// - `m`: A 矩阵行数
/// - `k`: A 矩阵列数 / B 矩阵行数
/// - `n`: B 矩阵列数
///
/// # 返回
/// 批量矩阵乘法结果
#[cfg(feature = "wgpu-backend")]
pub async fn batch_matmul_gpu(
    device: &WgpuDevice,
    a_matrices: &[f32],
    b_matrices: &[f32],
    batch_size: u32,
    m: u32,
    k: u32,
    n: u32,
) -> Result<BatchMatmulResult, String> {
    // 创建着色器模块
    let shader = device.create_shader_module(BATCH_MATMUL_SHADER);

    // 创建缓冲区
    let a_size = (batch_size * m * k * 4) as u64; // f32 = 4 bytes
    let b_size = (batch_size * k * n * 4) as u64;
    let c_size = (batch_size * m * n * 4) as u64;

    let a_buffer = device.create_buffer(
        a_size,
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
    );
    let b_buffer = device.create_buffer(
        b_size,
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
    );
    let c_buffer = device.create_buffer(
        c_size,
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    );

    // 创建 uniform 缓冲区（维度信息）
    let dims = [batch_size, m, k, n];
    let dims_bytes: Vec<u8> = dims.iter().flat_map(|&x| x.to_le_bytes()).collect();
    let dims_buffer = device.create_buffer(
        dims_bytes.len() as u64,
        wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    );

    // 写入数据
    let a_bytes: Vec<u8> = a_matrices.iter().flat_map(|&x| x.to_le_bytes()).collect();
    let b_bytes: Vec<u8> = b_matrices.iter().flat_map(|&x| x.to_le_bytes()).collect();

    device.write_buffer(&a_buffer, 0, &a_bytes);
    device.write_buffer(&b_buffer, 0, &b_bytes);
    device.write_buffer(&dims_buffer, 0, &dims_bytes);

    // 创建绑定组布局
    let bind_group_layout =
        device
            .device()
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Batch Matmul Bind Group Layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: true },
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: true },
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Storage { read_only: false },
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 3,
                        visibility: wgpu::ShaderStages::COMPUTE,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                ],
            });

    // 创建绑定组
    let bind_group = device
        .device()
        .create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Batch Matmul Bind Group"),
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: a_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: b_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: c_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: dims_buffer.as_entire_binding(),
                },
            ],
        });

    // 创建计算管线
    let pipeline_layout = device
        .device()
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Batch Matmul Pipeline Layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

    let pipeline = device
        .device()
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Batch Matmul Pipeline"),
            layout: Some(&pipeline_layout),
            module: &shader,
            entry_point: "main",
        });

    // 调度计算
    let workgroup_x = (m + 15) / 16;
    let workgroup_y = (n + 15) / 16;
    let workgroup_z = batch_size;

    device.dispatch_compute(
        &pipeline,
        &bind_group,
        (workgroup_x, workgroup_y, workgroup_z),
    );

    // 读取结果
    let result_bytes = device.read_buffer(&c_buffer).await?;
    let result_data: Vec<f32> = result_bytes
        .chunks_exact(4)
        .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect();

    Ok(BatchMatmulResult {
        data: result_data,
        batch_size: batch_size as usize,
        rows: m as usize,
        cols: n as usize,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(feature = "std"))]
    use alloc::vec;

    #[test]
    fn test_batch_matmul_cpu() {
        // 2 个 2x2 矩阵乘以 2 个 2x2 矩阵
        let a = vec![
            1.0, 2.0, // A[0] = [[1, 2],
            3.0, 4.0, //         [3, 4]]
            1.0, 0.0, // A[1] = [[1, 0],
            0.0, 1.0, //         [0, 1]]
        ];
        let b = vec![
            2.0, 0.0, // B[0] = [[2, 0],
            1.0, 2.0, //         [1, 2]]
            1.0, 1.0, // B[1] = [[1, 1],
            1.0, 1.0, //         [1, 1]]
        ];

        let result = batch_matmul_cpu(&a, &b, 2, 2, 2, 2);

        assert_eq!(result.batch_size, 2);
        assert_eq!(result.rows, 2);
        assert_eq!(result.cols, 2);

        // C[0] = A[0] * B[0] = [[4, 4], [10, 8]]
        assert_eq!(result.data[0], 4.0);
        assert_eq!(result.data[1], 4.0);
        assert_eq!(result.data[2], 10.0);
        assert_eq!(result.data[3], 8.0);

        // C[1] = A[1] * B[1] = [[1, 1], [1, 1]]
        assert_eq!(result.data[4], 1.0);
        assert_eq!(result.data[5], 1.0);
        assert_eq!(result.data[6], 1.0);
        assert_eq!(result.data[7], 1.0);
    }

    #[test]
    fn test_batch_matmul_single() {
        // 单个矩阵乘法
        let a = vec![1.0, 2.0, 3.0, 4.0]; // 2x2
        let b = vec![1.0, 0.0, 0.0, 1.0]; // 2x2 单位矩阵

        let result = batch_matmul_cpu(&a, &b, 1, 2, 2, 2);

        // 结果应该等于 A
        assert_eq!(result.data, vec![1.0, 2.0, 3.0, 4.0]);
    }
}
