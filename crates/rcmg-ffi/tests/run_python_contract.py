"""加载本次实际编译的扩展，避免误测另一个已安装版本。"""
import argparse
import importlib.machinery
import importlib.util
import json
from pathlib import Path
import sys
import unittest

parser = argparse.ArgumentParser()
parser.add_argument("--library", required=True, type=Path)
parser.add_argument("--report", required=True, type=Path)
args = parser.parse_args()
library = args.library.resolve(strict=True)
loader = importlib.machinery.ExtensionFileLoader("rcmg", str(library))
spec = importlib.util.spec_from_file_location("rcmg", library, loader=loader)
module = importlib.util.module_from_spec(spec)
loader.exec_module(module)
sys.modules["rcmg"] = module
suite = unittest.defaultTestLoader.discover(str(Path(__file__).parent), "test_*.py")
result = unittest.TextTestRunner(verbosity=2).run(suite)
args.report.write_text(json.dumps({
    "status": "passed" if result.wasSuccessful() else "failed",
    "library": str(library), "Python": sys.version,
    "tests": result.testsRun, "skipped": len(result.skipped),
    "failures": len(result.failures), "errors": len(result.errors),
    "numpy_feature": hasattr(module.Tensor, "from_numpy"),
    "torch_available": module.torch_available(),
}, indent=2) + "\n", encoding="utf-8")
sys.exit(0 if result.wasSuccessful() else 1)
