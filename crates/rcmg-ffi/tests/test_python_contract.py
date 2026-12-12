"""真实加载RCMG扩展后核对边界；不在Python复制数学实现。"""
import math
import unittest

import rcmg


class PythonContract(unittest.TestCase):
    def test_vector_and_affine_contract(self):
        v = rcmg.Vec3(3, 4, 0)
        self.assertEqual(v.length(), 5)
        self.assertEqual(v.dot(rcmg.Vec3(1, 2, 3)), 11)
        moved = rcmg.Mat4.from_translation(rcmg.Vec3(10, 20, 30)).transform_point(v)
        self.assertEqual((moved.x, moved.y, moved.z), (13, 24, 30))
        self.assertEqual((v.x, v.y, v.z), (3, 4, 0))

    def test_quaternion_matrix_agree(self):
        q = rcmg.Quat.from_axis_angle(rcmg.Vec3(0, 0, 1), math.pi / 2)
        a = q.rotate(rcmg.Vec3(1, 0, 0))
        b = rcmg.Mat4.from_quat(q).transform_point(rcmg.Vec3(1, 0, 0))
        self.assertAlmostEqual(a.x, 0, places=6)
        self.assertAlmostEqual(a.y, 1, places=6)
        self.assertAlmostEqual(b.x, a.x, places=6)
        self.assertAlmostEqual(b.y, a.y, places=6)

    def test_tensor_operations_and_source_identity(self):
        a = rcmg.Tensor([2, 2], [1, 2, 3, 4])
        b = rcmg.Tensor([2, 2], [2, 0, 1, 2])
        self.assertEqual(a.matmul(b).to_list(), [4, 4, 10, 8])
        self.assertEqual((a - b).to_list(), [-1, 2, 2, 2])
        self.assertEqual((a + b).to_list(), [3, 2, 4, 6])
        self.assertEqual((a * b).to_list(), [2, 0, 3, 8])
        self.assertEqual(a.transpose().to_list(), [1, 3, 2, 4])
        self.assertEqual(a.reshape([4]).to_list(), [1, 2, 3, 4])
        self.assertEqual((a.sum(), a.mean(), a.min(), a.max()), (10, 2.5, 1, 4))
        self.assertEqual(a.to_list(), [1, 2, 3, 4])

    def test_tensor_invalid_input_is_error_not_panic(self):
        for shape in ([2, 3], [2**63, 2], [0, 2**63, 2]):
            with self.assertRaises(ValueError):
                rcmg.Tensor(shape, [1, 2, 3, 4])
        a = rcmg.Tensor.ones([2, 2])
        with self.assertRaises(IndexError):
            a.set([2, 0], 9)
        with self.assertRaises(IndexError):
            a.get([0])
        with self.assertRaises(ValueError):
            a.reshape([3])
        with self.assertRaises(ValueError):
            a + rcmg.Tensor.ones([4])
        self.assertEqual(a.to_list(), [1, 1, 1, 1])

    def test_scalar_and_zero_extent(self):
        self.assertEqual(rcmg.Tensor([], [3]).get([]), 3)
        a = rcmg.Tensor.zeros([2, 0, 3])
        self.assertEqual((a.shape, a.to_list(), a.sum()), ([2, 0, 3], [], 0))

    def test_numpy_logical_order_and_copy(self):
        if not hasattr(rcmg.Tensor, "from_numpy"):
            self.skipTest("numpy feature disabled")
        import numpy as np
        original = np.arange(12, dtype=np.float32).reshape(3, 4)
        for view in (original.T, original[:, ::-2], np.asfortranarray(original)):
            tensor = rcmg.Tensor.from_numpy(view)
            self.assertEqual(tensor.shape, list(view.shape))
            self.assertEqual(tensor.to_list(), view.flatten(order="C").tolist())
            exported = tensor.to_numpy()
            np.testing.assert_array_equal(exported, view)
            exported.flat[0] = -100
            self.assertNotEqual(tensor.to_list()[0], -100)
        with self.assertRaises(TypeError):
            rcmg.Tensor.from_numpy(original.astype(np.float64))
        original[0, 0] = 99
        self.assertNotEqual(tensor.to_list()[0], 99)

    def test_copy_claim_and_missing_torch(self):
        self.assertFalse(rcmg.supports_zero_copy())
        if not rcmg.torch_available():
            with self.assertRaises(ModuleNotFoundError):
                rcmg.Tensor.ones([2]).to_torch()


if __name__ == "__main__":
    unittest.main(verbosity=2)
