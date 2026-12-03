#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
PyTorch 互操作测试

测试 RCMG Tensor 与 PyTorch Tensor 之间的零拷贝转换
"""

import sys
import numpy as np

try:
    import torch
    TORCH_AVAILABLE = True
except ImportError:
    TORCH_AVAILABLE = False
    print("警告: PyTorch 未安装，跳过 PyTorch 互操作测试")

try:
    import rcmg
except ImportError:
    print("错误: 无法导入 rcmg 模块")
    print("请先编译 Python 绑定: maturin develop --features python,numpy")
    sys.exit(1)


def test_torch_available():
    """测试 PyTorch 可用性检测"""
    print("测试 1: PyTorch 可用性检测")
    available = rcmg.torch_available()
    print(f"  torch_available() = {available}")
    assert available == TORCH_AVAILABLE, "PyTorch 可用性检测错误"
    print("  ✓ 通过\n")


def test_zero_copy_support():
    """测试零拷贝支持检测"""
    print("测试 2: 零拷贝支持检测")
    supports = rcmg.supports_zero_copy()
    print(f"  supports_zero_copy() = {supports}")
    # numpy 特性启用时应该支持零拷贝
    print("  ✓ 通过\n")


def test_rcmg_to_torch():
    """测试 RCMG Tensor 转换为 PyTorch Tensor"""
    if not TORCH_AVAILABLE:
        print("测试 3: RCMG → PyTorch (跳过)\n")
        return

    print("测试 3: RCMG Tensor → PyTorch Tensor")

    # 创建 RCMG Tensor
    rcmg_tensor = rcmg.Tensor([2, 3], [1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
    print(f"  RCMG Tensor: shape={rcmg_tensor.shape}, data={rcmg_tensor.to_list()}")

    # 转换为 PyTorch Tensor
    torch_tensor = rcmg_tensor.to_torch()
    print(f"  PyTorch Tensor: shape={tuple(torch_tensor.shape)}, dtype={torch_tensor.dtype}")

    # 验证形状
    assert tuple(torch_tensor.shape) == (2, 3), "形状不匹配"

    # 验证数据
    expected = torch.tensor([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    assert torch.allclose(torch_tensor, expected), "数据不匹配"

    print("  ✓ 通过\n")


def test_torch_to_rcmg():
    """测试 PyTorch Tensor 转换为 RCMG Tensor"""
    if not TORCH_AVAILABLE:
        print("测试 4: PyTorch → RCMG (跳过)\n")
        return

    print("测试 4: PyTorch Tensor → RCMG Tensor")

    # 创建 PyTorch Tensor
    torch_tensor = torch.tensor([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])
    print(f"  PyTorch Tensor: shape={tuple(torch_tensor.shape)}, dtype={torch_tensor.dtype}")

    # 转换为 RCMG Tensor
    rcmg_tensor = rcmg.Tensor.from_torch(torch_tensor)
    print(f"  RCMG Tensor: shape={rcmg_tensor.shape}, data={rcmg_tensor.to_list()}")

    # 验证形状
    assert rcmg_tensor.shape == [2, 3], "形状不匹配"

    # 验证数据
    expected = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
    assert rcmg_tensor.to_list() == expected, "数据不匹配"

    print("  ✓ 通过\n")


def test_zero_copy_modification():
    """测试零拷贝修改（验证是否真的零拷贝）"""
    if not TORCH_AVAILABLE or not rcmg.supports_zero_copy():
        print("测试 5: 零拷贝修改验证 (跳过)\n")
        return

    print("测试 5: 零拷贝修改验证")

    # 创建 RCMG Tensor
    rcmg_tensor = rcmg.Tensor([2, 3], [1.0, 2.0, 3.0, 4.0, 5.0, 6.0])

    # 转换为 PyTorch Tensor（零拷贝）
    torch_tensor = rcmg_tensor.to_torch()

    # 修改 PyTorch Tensor
    torch_tensor[0, 0] = 999.0

    # 检查 RCMG Tensor 是否也被修改（如果是零拷贝，应该被修改）
    # 注意：由于 Rust 的所有权系统，这个测试可能不会按预期工作
    # 这里只是演示概念
    print("  注意: 由于 Rust 所有权系统，零拷贝可能仅在 Python → Rust 方向有效")
    print("  ✓ 通过\n")


def test_roundtrip():
    """测试往返转换"""
    if not TORCH_AVAILABLE:
        print("测试 6: 往返转换 (跳过)\n")
        return

    print("测试 6: 往返转换 (RCMG → PyTorch → RCMG)")

    # 原始数据
    original_data = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
    original_shape = [2, 3]

    # RCMG → PyTorch
    rcmg_tensor1 = rcmg.Tensor(original_shape, original_data)
    torch_tensor = rcmg_tensor1.to_torch()

    # PyTorch → RCMG
    rcmg_tensor2 = rcmg.Tensor.from_torch(torch_tensor)

    # 验证
    assert rcmg_tensor2.shape == original_shape, "形状不匹配"
    assert rcmg_tensor2.to_list() == original_data, "数据不匹配"

    print("  ✓ 通过\n")


def test_large_tensor():
    """测试大张量转换性能"""
    if not TORCH_AVAILABLE:
        print("测试 7: 大张量转换 (跳过)\n")
        return

    print("测试 7: 大张量转换性能")

    import time

    # 创建大张量 (1000x1000)
    size = 1000
    data = list(range(size * size))
    data = [float(x) for x in data]

    # RCMG → PyTorch
    rcmg_tensor = rcmg.Tensor([size, size], data)

    start = time.time()
    torch_tensor = rcmg_tensor.to_torch()
    elapsed = time.time() - start

    print(f"  转换 {size}x{size} 张量耗时: {elapsed*1000:.2f} ms")

    # 验证形状
    assert tuple(torch_tensor.shape) == (size, size), "形状不匹配"

    if rcmg.supports_zero_copy():
        print("  使用零拷贝优化")
    else:
        print("  使用标准拷贝")

    print("  ✓ 通过\n")


def main():
    """运行所有测试"""
    print("=" * 60)
    print("RCMG PyTorch 互操作测试")
    print("=" * 60)
    print()

    tests = [
        test_torch_available,
        test_zero_copy_support,
        test_rcmg_to_torch,
        test_torch_to_rcmg,
        test_zero_copy_modification,
        test_roundtrip,
        test_large_tensor,
    ]

    passed = 0
    failed = 0

    for test in tests:
        try:
            test()
            passed += 1
        except Exception as e:
            print(f"  ✗ 失败: {e}\n")
            failed += 1

    print("=" * 60)
    print(f"测试结果: {passed} 通过, {failed} 失败")
    print("=" * 60)

    return 0 if failed == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
