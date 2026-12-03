//! WGPU 后端实现

#[cfg(not(feature = "std"))]
extern crate alloc;

#[cfg(not(feature = "std"))]
use alloc::{format, string::String, vec::Vec};

use super::GpuBackend;

/// WGPU 设备上下文
pub struct WgpuDevice {
    #[cfg(feature = "wgpu-backend")]
    device: wgpu::Device,
    #[cfg(feature = "wgpu-backend")]
    queue: wgpu::Queue,
    #[cfg(feature = "wgpu-backend")]
    adapter_info: wgpu::AdapterInfo,
}

impl WgpuDevice {
    /// 创建 WGPU 设备
    ///
    /// # 示例
    ///
    /// ```no_run
    /// use rcmg_gpu::wgpu_impl::WgpuDevice;
    ///
    /// let device = WgpuDevice::new().expect("Failed to create WGPU device");
    /// ```
    #[cfg(feature = "wgpu-backend")]
    pub fn new() -> Result<Self, String> {
        pollster::block_on(Self::new_async())
    }

    #[cfg(feature = "wgpu-backend")]
    async fn new_async() -> Result<Self, String> {
        // 创建实例
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        // 请求适配器
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: None,
                force_fallback_adapter: false,
            })
            .await
            .ok_or("Failed to find suitable GPU adapter")?;

        let adapter_info = adapter.get_info();

        // 请求设备和队列
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("RCMG GPU Device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                },
                None,
            )
            .await
            .map_err(|e| format!("Failed to create device: {}", e))?;

        Ok(Self {
            device,
            queue,
            adapter_info,
        })
    }

    #[cfg(not(feature = "wgpu-backend"))]
    pub fn new() -> Result<Self, String> {
        Err("WGPU backend not enabled".to_string())
    }

    /// 获取设备引用
    #[cfg(feature = "wgpu-backend")]
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    /// 获取队列引用
    #[cfg(feature = "wgpu-backend")]
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    /// 创建计算着色器模块
    ///
    /// # 参数
    /// - `source`: WGSL 着色器源码
    ///
    /// # 返回
    /// 着色器模块
    #[cfg(feature = "wgpu-backend")]
    pub fn create_shader_module(&self, source: &str) -> wgpu::ShaderModule {
        self.device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Compute Shader"),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            })
    }

    /// 创建存储缓冲区
    ///
    /// # 参数
    /// - `size`: 缓冲区大小（字节）
    /// - `usage`: 缓冲区用途
    ///
    /// # 返回
    /// GPU 缓冲区
    #[cfg(feature = "wgpu-backend")]
    pub fn create_buffer(&self, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
        self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Storage Buffer"),
            size,
            usage,
            mapped_at_creation: false,
        })
    }

    /// 写入数据到缓冲区
    #[cfg(feature = "wgpu-backend")]
    pub fn write_buffer(&self, buffer: &wgpu::Buffer, offset: u64, data: &[u8]) {
        self.queue.write_buffer(buffer, offset, data);
    }

    /// 读取缓冲区数据
    #[cfg(feature = "wgpu-backend")]
    pub async fn read_buffer(&self, buffer: &wgpu::Buffer) -> Result<Vec<u8>, String> {
        let size = buffer.size();

        // 创建临时缓冲区用于读取
        let staging_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Staging Buffer"),
            size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // 复制数据到临时缓冲区
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Copy Encoder"),
            });
        encoder.copy_buffer_to_buffer(buffer, 0, &staging_buffer, 0, size);
        self.queue.submit(Some(encoder.finish()));

        // 映射并读取数据
        let buffer_slice = staging_buffer.slice(..);
        let (sender, receiver) = futures_intrusive::channel::shared::oneshot_channel();
        buffer_slice.map_async(wgpu::MapMode::Read, move |result| {
            sender.send(result).ok();
        });

        self.device.poll(wgpu::Maintain::Wait);

        receiver
            .receive()
            .await
            .ok_or("Failed to receive map result")?
            .map_err(|e| format!("Failed to map buffer: {:?}", e))?;

        let data = buffer_slice.get_mapped_range();
        let result = data.to_vec();
        drop(data);
        staging_buffer.unmap();

        Ok(result)
    }

    /// 执行计算着色器
    ///
    /// # 参数
    /// - `shader`: 着色器模块
    /// - `bind_group_layout`: 绑定组布局
    /// - `bind_group`: 绑定组
    /// - `workgroup_count`: 工作组数量 (x, y, z)
    #[cfg(feature = "wgpu-backend")]
    pub fn dispatch_compute(
        &self,
        pipeline: &wgpu::ComputePipeline,
        bind_group: &wgpu::BindGroup,
        workgroup_count: (u32, u32, u32),
    ) {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Compute Encoder"),
            });

        {
            let mut compute_pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("Compute Pass"),
                timestamp_writes: None,
            });
            compute_pass.set_pipeline(pipeline);
            compute_pass.set_bind_group(0, bind_group, &[]);
            compute_pass.dispatch_workgroups(
                workgroup_count.0,
                workgroup_count.1,
                workgroup_count.2,
            );
        }

        self.queue.submit(Some(encoder.finish()));
    }
}

impl GpuBackend for WgpuDevice {
    fn name(&self) -> &str {
        "WGPU"
    }

    #[cfg(feature = "wgpu-backend")]
    fn device_name(&self) -> &str {
        &self.adapter_info.name
    }

    #[cfg(not(feature = "wgpu-backend"))]
    fn device_name(&self) -> &str {
        "Unknown"
    }

    fn compute_capability(&self) -> (u32, u32) {
        (1, 0)
    }

    fn global_memory_size(&self) -> usize {
        0 // WGPU 不直接暴露内存大小
    }
}

#[cfg(all(test, feature = "wgpu-backend"))]
mod tests {
    use super::*;

    #[test]
    fn test_wgpu_device_creation() {
        // 注意：此测试需要 GPU 环境
        if let Ok(_device) = WgpuDevice::new() {
            // Device created successfully
        }
    }

    #[test]
    fn test_buffer_operations() {
        if let Ok(device) = WgpuDevice::new() {
            let buffer = device.create_buffer(
                256,
                wgpu::BufferUsages::STORAGE
                    | wgpu::BufferUsages::COPY_DST
                    | wgpu::BufferUsages::COPY_SRC,
            );

            let data = vec![1u8, 2, 3, 4];
            device.write_buffer(&buffer, 0, &data);
        }
    }
}
