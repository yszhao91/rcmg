//! 未实现后端必须明确拒绝，不能把默认描述当成检测到硬件。
use rcmg_gpu::{GpuBackend, cann::CannBackend, cuda::CudaBackend};

#[test]
fn cuda_creation_cannot_acknowledge_an_unimplemented_device() {
    assert!(CudaBackend::new().is_err());
    let dormant = CudaBackend::default();
    assert_eq!(dormant.compute_capability(), (0, 0));
    assert_eq!(dormant.global_memory_size(), 0);
    assert!(dormant.malloc(1024).is_err());
    assert!(dormant.synchronize().is_err());
}

#[test]
fn cann_creation_cannot_acknowledge_an_unimplemented_device() {
    assert!(CannBackend::new().is_err());
    let dormant = CannBackend::default();
    assert_eq!(dormant.compute_capability(), (0, 0));
    assert_eq!(dormant.global_memory_size(), 0);
    assert!(dormant.malloc(1024).is_err());
    assert!(dormant.synchronize().is_err());
}

#[test]
fn cuda_launch_description_rejects_zero_blocks_without_panicking() {
    use rcmg_gpu::cuda::CudaKernelConfig;
    assert_eq!(
        CudaKernelConfig::new_1d(1000, 0).err(),
        Some("gpu.cuda.block_size.zero")
    );
    for block in [(0, 16), (16, 0), (0, 0)] {
        assert_eq!(
            CudaKernelConfig::new_2d(1920, 1080, block).err(),
            Some("gpu.cuda.block_size.zero")
        );
    }
    let large = CudaKernelConfig::new_1d(u32::MAX, 1).unwrap();
    assert_eq!(large.grid_dim, (u32::MAX, 1, 1));
    let planar = CudaKernelConfig::new_2d(u32::MAX, u32::MAX, (16, 16)).unwrap();
    assert_eq!(planar.grid_dim, (268_435_456, 268_435_456, 1));
}
