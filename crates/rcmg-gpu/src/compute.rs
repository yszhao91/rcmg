//! GPU 计算调度

use super::buffer::BufferHandle;

#[cfg(not(feature = "std"))]
use alloc::vec::Vec;

/// 工作组大小
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkgroupSize {
    /// X 维度
    pub x: u32,
    /// Y 维度
    pub y: u32,
    /// Z 维度
    pub z: u32,
}

impl WorkgroupSize {
    /// 创建 1D 工作组
    pub const fn linear(x: u32) -> Self {
        Self { x, y: 1, z: 1 }
    }

    /// 创建 2D 工作组
    pub const fn planar(x: u32, y: u32) -> Self {
        Self { x, y, z: 1 }
    }

    /// 创建 3D 工作组
    pub const fn volumetric(x: u32, y: u32, z: u32) -> Self {
        Self { x, y, z }
    }

    /// 计算总工作项数
    pub const fn total(&self) -> u32 {
        self.x * self.y * self.z
    }
}

/// 计算管线描述符
#[derive(Debug, Clone)]
pub struct ComputePipelineDescriptor {
    /// 着色器入口点名称
    pub entry_point: &'static str,
    /// 工作组大小
    pub workgroup_size: WorkgroupSize,
}

/// 计算管线句柄
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComputePipelineHandle(pub usize);

/// 计算通道（用于记录计算命令）
pub struct ComputePass {
    /// 绑定的管线
    pipeline: Option<ComputePipelineHandle>,
    /// 绑定的缓冲区
    bound_buffers: Vec<(u32, BufferHandle)>,
    /// 调度命令
    dispatches: Vec<WorkgroupSize>,
}

impl ComputePass {
    /// 创建新的计算通道
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_gpu::compute::ComputePass;
    ///
    /// let mut pass = ComputePass::new();
    /// ```
    pub fn new() -> Self {
        Self {
            pipeline: None,
            bound_buffers: Vec::new(),
            dispatches: Vec::new(),
        }
    }

    /// 设置计算管线
    pub fn set_pipeline(&mut self, pipeline: ComputePipelineHandle) {
        self.pipeline = Some(pipeline);
    }

    /// 绑定缓冲区到绑定点
    ///
    /// # 参数
    /// - `binding`: 绑定点索引
    /// - `buffer`: 缓冲区句柄
    pub fn set_bind_group(&mut self, binding: u32, buffer: BufferHandle) {
        self.bound_buffers.push((binding, buffer));
    }

    /// 调度计算工作
    ///
    /// # 参数
    /// - `workgroup_count`: 工作组数量
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_gpu::compute::{ComputePass, WorkgroupSize};
    ///
    /// let mut pass = ComputePass::new();
    /// pass.dispatch(WorkgroupSize::linear(256));
    /// ```
    pub fn dispatch(&mut self, workgroup_count: WorkgroupSize) {
        self.dispatches.push(workgroup_count);
    }

    /// 获取调度命令数量
    pub fn dispatch_count(&self) -> usize {
        self.dispatches.len()
    }

    /// 获取绑定的缓冲区数量
    pub fn bound_buffer_count(&self) -> usize {
        self.bound_buffers.len()
    }
}

impl Default for ComputePass {
    fn default() -> Self {
        Self::new()
    }
}

/// 计算调度器
pub struct ComputeScheduler {
    /// 已创建的管线
    pipelines: Vec<ComputePipelineDescriptor>,
    /// 下一个管线 ID
    next_pipeline_id: usize,
}

impl ComputeScheduler {
    /// 创建新的计算调度器
    pub fn new() -> Self {
        Self {
            pipelines: Vec::new(),
            next_pipeline_id: 0,
        }
    }

    /// 创建计算管线
    ///
    /// # 参数
    /// - `desc`: 管线描述符
    ///
    /// # 返回
    /// 管线句柄
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_gpu::compute::{ComputeScheduler, ComputePipelineDescriptor, WorkgroupSize};
    ///
    /// let mut scheduler = ComputeScheduler::new();
    ///
    /// let desc = ComputePipelineDescriptor {
    ///     entry_point: "main",
    ///     workgroup_size: WorkgroupSize::linear(256),
    /// };
    ///
    /// let pipeline = scheduler.create_pipeline(desc);
    /// ```
    pub fn create_pipeline(&mut self, desc: ComputePipelineDescriptor) -> ComputePipelineHandle {
        let id = self.next_pipeline_id;
        self.next_pipeline_id += 1;
        self.pipelines.push(desc);
        ComputePipelineHandle(id)
    }

    /// 获取管线描述符
    pub fn get_pipeline_descriptor(
        &self,
        handle: ComputePipelineHandle,
    ) -> Option<&ComputePipelineDescriptor> {
        self.pipelines.get(handle.0)
    }

    /// 创建计算通道
    pub fn begin_compute_pass(&self) -> ComputePass {
        ComputePass::new()
    }

    /// 提交计算通道
    ///
    /// # 参数
    /// - `pass`: 计算通道
    ///
    /// # 返回
    /// 提交是否成功
    pub fn submit_compute_pass(&self, pass: ComputePass) -> bool {
        // 验证管线已设置
        if pass.pipeline.is_none() {
            return false;
        }

        // 验证至少有一个调度命令
        if pass.dispatches.is_empty() {
            return false;
        }

        // 实际实现应该提交到 GPU
        true
    }

    /// 获取管线数量
    pub fn pipeline_count(&self) -> usize {
        self.pipelines.len()
    }
}

impl Default for ComputeScheduler {
    fn default() -> Self {
        Self::new()
    }
}

/// 批处理计算辅助函数
pub mod batch {

    /// 计算 1D 工作组数量
    ///
    /// # 参数
    /// - `total_items`: 总工作项数
    /// - `workgroup_size`: 工作组大小
    ///
    /// # 返回
    /// 所需工作组数量
    ///
    /// # 示例
    ///
    /// ```
    /// use rcmg_gpu::compute::batch::compute_workgroup_count_1d;
    ///
    /// let workgroups = compute_workgroup_count_1d(1000, 256);
    /// assert_eq!(workgroups, 4); // ceil(1000 / 256) = 4
    /// ```
    pub fn compute_workgroup_count_1d(total_items: u32, workgroup_size: u32) -> u32 {
        total_items.div_ceil(workgroup_size)
    }

    /// 计算 2D 工作组数量
    pub fn compute_workgroup_count_2d(
        total_x: u32,
        total_y: u32,
        workgroup_x: u32,
        workgroup_y: u32,
    ) -> (u32, u32) {
        let x = compute_workgroup_count_1d(total_x, workgroup_x);
        let y = compute_workgroup_count_1d(total_y, workgroup_y);
        (x, y)
    }

    /// 计算 3D 工作组数量
    pub fn compute_workgroup_count_3d(
        total_x: u32,
        total_y: u32,
        total_z: u32,
        workgroup_x: u32,
        workgroup_y: u32,
        workgroup_z: u32,
    ) -> (u32, u32, u32) {
        let x = compute_workgroup_count_1d(total_x, workgroup_x);
        let y = compute_workgroup_count_1d(total_y, workgroup_y);
        let z = compute_workgroup_count_1d(total_z, workgroup_z);
        (x, y, z)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ComputePass, ComputePipelineDescriptor, ComputePipelineHandle, ComputeScheduler,
        WorkgroupSize,
    };
    use crate::buffer::BufferHandle;

    #[test]
    fn test_workgroup_size() {
        let linear = WorkgroupSize::linear(256);
        assert_eq!(linear.x, 256);
        assert_eq!(linear.y, 1);
        assert_eq!(linear.z, 1);
        assert_eq!(linear.total(), 256);

        let planar = WorkgroupSize::planar(16, 16);
        assert_eq!(planar.total(), 256);

        let volumetric = WorkgroupSize::volumetric(8, 8, 4);
        assert_eq!(volumetric.total(), 256);
    }

    #[test]
    fn test_compute_pass() {
        let mut pass = ComputePass::new();

        let pipeline = ComputePipelineHandle(0);
        pass.set_pipeline(pipeline);

        let buffer = BufferHandle(0);
        pass.set_bind_group(0, buffer);

        pass.dispatch(WorkgroupSize::linear(256));

        assert_eq!(pass.dispatch_count(), 1);
        assert_eq!(pass.bound_buffer_count(), 1);
    }

    #[test]
    fn test_compute_scheduler() {
        let mut scheduler = ComputeScheduler::new();

        let desc = ComputePipelineDescriptor {
            entry_point: "main",
            workgroup_size: WorkgroupSize::linear(256),
        };

        let pipeline = scheduler.create_pipeline(desc);
        assert_eq!(scheduler.pipeline_count(), 1);

        let retrieved = scheduler.get_pipeline_descriptor(pipeline);
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().entry_point, "main");
    }

    #[test]
    fn test_submit_compute_pass() {
        let mut scheduler = ComputeScheduler::new();

        let desc = ComputePipelineDescriptor {
            entry_point: "main",
            workgroup_size: WorkgroupSize::linear(256),
        };

        let pipeline = scheduler.create_pipeline(desc);

        let mut pass = scheduler.begin_compute_pass();
        pass.set_pipeline(pipeline);
        pass.dispatch(WorkgroupSize::linear(256));

        let success = scheduler.submit_compute_pass(pass);
        assert!(success);
    }

    #[test]
    fn test_batch_helpers() {
        use super::batch::*;

        assert_eq!(compute_workgroup_count_1d(1000, 256), 4);
        assert_eq!(compute_workgroup_count_1d(256, 256), 1);
        assert_eq!(compute_workgroup_count_1d(257, 256), 2);

        let (x, y) = compute_workgroup_count_2d(1920, 1080, 16, 16);
        assert_eq!(x, 120);
        assert_eq!(y, 68);
    }
}
