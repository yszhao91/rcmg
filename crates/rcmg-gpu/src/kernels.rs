//! GPU 计算内核
//!
//! 提供常用的 GPU 计算内核实现

/// 局部矢量瓦片判定。宿主绑定只读 clip_words（u32 数组），由
/// rcmg-algo 的 VectorClipTile 生成。供片元和计算阶段共用，无设备或队列所有权。
pub const VECTOR_TILE_WGSL: &str = include_str!("vector_tile.wgsl");

/// 矩阵乘法着色器（WGSL）
///
/// 计算 C = A * B，其中：
/// - A: M x K 矩阵
/// - B: K x N 矩阵
/// - C: M x N 矩阵
pub const MATMUL_SHADER: &str = r#"
@group(0) @binding(0) var<storage, read> matrix_a: array<f32>;
@group(0) @binding(1) var<storage, read> matrix_b: array<f32>;
@group(0) @binding(2) var<storage, read_write> matrix_c: array<f32>;
@group(0) @binding(3) var<uniform> dims: vec3<u32>; // M, K, N

@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let row = global_id.x;
    let col = global_id.y;

    let M = dims.x;
    let K = dims.y;
    let N = dims.z;

    if (row >= M || col >= N) {
        return;
    }

    var sum = 0.0;
    for (var k = 0u; k < K; k = k + 1u) {
        let a_val = matrix_a[row * K + k];
        let b_val = matrix_b[k * N + col];
        sum = sum + a_val * b_val;
    }

    matrix_c[row * N + col] = sum;
}
"#;

/// 批量矩阵乘法着色器（WGSL）
///
/// 计算批量矩阵乘法：`C[i] = A[i] * B[i]`
/// - batch_size: 批次大小
/// - M, K, N: 矩阵维度
pub const BATCH_MATMUL_SHADER: &str = r#"
@group(0) @binding(0) var<storage, read> matrix_a: array<f32>;
@group(0) @binding(1) var<storage, read> matrix_b: array<f32>;
@group(0) @binding(2) var<storage, read_write> matrix_c: array<f32>;
@group(0) @binding(3) var<uniform> dims: vec4<u32>; // batch_size, M, K, N

@compute @workgroup_size(16, 16, 1)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let batch = global_id.z;
    let row = global_id.x;
    let col = global_id.y;

    let batch_size = dims.x;
    let M = dims.y;
    let K = dims.z;
    let N = dims.w;

    if (batch >= batch_size || row >= M || col >= N) {
        return;
    }

    let matrix_size = M * K;
    let result_size = M * N;

    let a_offset = batch * matrix_size;
    let b_offset = batch * (K * N);
    let c_offset = batch * result_size;

    var sum = 0.0;
    for (var k = 0u; k < K; k = k + 1u) {
        let a_val = matrix_a[a_offset + row * K + k];
        let b_val = matrix_b[b_offset + k * N + col];
        sum = sum + a_val * b_val;
    }

    matrix_c[c_offset + row * N + col] = sum;
}
"#;

/// 向量加法着色器（WGSL）
pub const VECTOR_ADD_SHADER: &str = r#"
@group(0) @binding(0) var<storage, read> vec_a: array<f32>;
@group(0) @binding(1) var<storage, read> vec_b: array<f32>;
@group(0) @binding(2) var<storage, read_write> vec_c: array<f32>;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let idx = global_id.x;
    vec_c[idx] = vec_a[idx] + vec_b[idx];
}
"#;

/// 向量点积着色器（WGSL）
///
/// 使用共享内存优化的归约算法
pub const VECTOR_DOT_SHADER: &str = r#"
@group(0) @binding(0) var<storage, read> vec_a: array<f32>;
@group(0) @binding(1) var<storage, read> vec_b: array<f32>;
@group(0) @binding(2) var<storage, read_write> partial_sums: array<f32>;

var<workgroup> shared_data: array<f32, 256>;

@compute @workgroup_size(256)
fn main(
    @builtin(global_invocation_id) global_id: vec3<u32>,
    @builtin(local_invocation_id) local_id: vec3<u32>,
    @builtin(workgroup_id) workgroup_id: vec3<u32>
) {
    let tid = local_id.x;
    let gid = global_id.x;

    // 每个线程计算一个部分积
    shared_data[tid] = vec_a[gid] * vec_b[gid];
    workgroupBarrier();

    // 归约求和
    var stride = 128u;
    while (stride > 0u) {
        if (tid < stride) {
            shared_data[tid] = shared_data[tid] + shared_data[tid + stride];
        }
        workgroupBarrier();
        stride = stride / 2u;
    }

    // 第一个线程写入结果
    if (tid == 0u) {
        partial_sums[workgroup_id.x] = shared_data[0];
    }
}
"#;

/// 矩阵转置着色器（WGSL）
pub const MATRIX_TRANSPOSE_SHADER: &str = r#"
@group(0) @binding(0) var<storage, read> input: array<f32>;
@group(0) @binding(1) var<storage, read_write> output: array<f32>;
@group(0) @binding(2) var<uniform> dims: vec2<u32>; // rows, cols

@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let row = global_id.x;
    let col = global_id.y;

    let rows = dims.x;
    let cols = dims.y;

    if (row >= rows || col >= cols) {
        return;
    }

    let input_idx = row * cols + col;
    let output_idx = col * rows + row;

    output[output_idx] = input[input_idx];
}
"#;

/// 元素级乘法着色器（WGSL）
pub const ELEMENT_WISE_MUL_SHADER: &str = r#"
@group(0) @binding(0) var<storage, read> vec_a: array<f32>;
@group(0) @binding(1) var<storage, read> vec_b: array<f32>;
@group(0) @binding(2) var<storage, read_write> vec_c: array<f32>;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let idx = global_id.x;
    vec_c[idx] = vec_a[idx] * vec_b[idx];
}
"#;

/// ReLU 激活函数着色器（WGSL）
pub const RELU_SHADER: &str = r#"
@group(0) @binding(0) var<storage, read> input: array<f32>;
@group(0) @binding(1) var<storage, read_write> output: array<f32>;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let idx = global_id.x;
    output[idx] = max(0.0, input[idx]);
}
"#;

/// Softmax 着色器（WGSL）
///
/// 注意：这是简化版本，实际使用需要两遍计算（max + exp + sum）
pub const SOFTMAX_SHADER: &str = r#"
@group(0) @binding(0) var<storage, read> input: array<f32>;
@group(0) @binding(1) var<storage, read_write> output: array<f32>;
@group(0) @binding(2) var<uniform> size: u32;

@compute @workgroup_size(256)
fn main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let idx = global_id.x;

    if (idx >= size) {
        return;
    }

    // 计算 exp(x)
    let exp_val = exp(input[idx]);

    // 注意：这里需要归约求和，简化版本假设已经计算好
    output[idx] = exp_val;
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shader_constants() {
        // 验证着色器字符串非空
        assert!(!MATMUL_SHADER.is_empty());
        assert!(!BATCH_MATMUL_SHADER.is_empty());
        assert!(!VECTOR_ADD_SHADER.is_empty());
        assert!(!VECTOR_DOT_SHADER.is_empty());
        assert!(!MATRIX_TRANSPOSE_SHADER.is_empty());
        assert!(!ELEMENT_WISE_MUL_SHADER.is_empty());
        assert!(!RELU_SHADER.is_empty());
        assert!(!SOFTMAX_SHADER.is_empty());
    }

    #[test]
    fn test_shader_syntax() {
        // 验证着色器包含必要的关键字
        assert!(MATMUL_SHADER.contains("@compute"));
        assert!(MATMUL_SHADER.contains("@workgroup_size"));
        assert!(BATCH_MATMUL_SHADER.contains("batch"));
        assert!(VECTOR_DOT_SHADER.contains("workgroupBarrier"));
    }
}
