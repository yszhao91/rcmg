"""可选PyTorch实测，缺少依赖明确skip，不把复制写成零拷贝。"""
import unittest
import rcmg


@unittest.skipUnless(rcmg.torch_available(), "PyTorch not installed")
class TorchContract(unittest.TestCase):
    def test_roundtrip(self):
        source = rcmg.Tensor([2, 3], [1, 2, 3, 4, 5, 6])
        restored = rcmg.Tensor.from_torch(source.to_torch())
        self.assertEqual(restored.shape, source.shape)
        self.assertEqual(restored.to_list(), source.to_list())

    def test_export_is_independent(self):
        source = rcmg.Tensor([2, 2], [1, 2, 3, 4])
        exported = source.to_torch()
        exported[0, 0] = 99
        self.assertEqual(source.to_list(), [1, 2, 3, 4])
        self.assertFalse(rcmg.supports_zero_copy())

    def test_import_is_independent(self):
        import torch
        source = torch.tensor([[1, 2], [3, 4]], dtype=torch.float32)
        restored = rcmg.Tensor.from_torch(source)
        source[0, 0] = 99
        self.assertEqual(restored.to_list(), [1, 2, 3, 4])


if __name__ == "__main__":
    unittest.main(verbosity=2)
