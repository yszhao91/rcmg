"""正式FFI与showcase分派边界：独立预设页不能冒充原生算法入口。"""
import copy
import json
from pathlib import Path
import unittest
from examples_runtime import validate_runtime

ROOT = Path(__file__).resolve().parents[1]


class RuntimeBoundaryTest(unittest.TestCase):
    def setUp(self):
        self.data = json.loads((ROOT / 'docs/examples/catalog.json').read_text(encoding='utf-8'))

    def test_current_formal_and_native_routes_are_valid(self):
        validate_runtime(self.data, ROOT)

    def test_formal_runtime_cannot_claim_undeclared_api_or_native_case(self):
        for key, value in [('api', 'notARegisteredAPI'), ('kind', 'showcase'),
                           ('presets', {}), ('execution', 'unbounded'), ('case_id', '../escape')]:
            with self.subTest(key=key):
                data = copy.deepcopy(self.data)
                entry = next(e for e in data['examples'] if e['id'] == 'web_planar_boolean')
                entry['runtime'][key] = value
                with self.assertRaises(ValueError):
                    validate_runtime(data, ROOT)


if __name__ == '__main__':
    unittest.main()
