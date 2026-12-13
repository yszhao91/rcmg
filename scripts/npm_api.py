"""消费FFI Owner唯一WASM出站清单；旧制品与当前制品按版本分别严格验面。"""
import json
from pathlib import Path
import re


def contract_path():
    """只认源仓库和独立发行两种已定义布局，不回溯任意祖先借用清单。"""
    here = Path(__file__).resolve()
    if here.parent.name == "oss_release":
        return here.parents[2] / "rcmg/crates/rcmg-ffi/wasm-api.json"
    if here.parent.name == "scripts":
        return here.parents[1] / "crates/rcmg-ffi/wasm-api.json"
    raise ValueError("未识别的npm配方布局")


def surface(version, path=None):
    """精确声明面，不因生成器多导出未知类型而自动提升公共合同。"""
    match = re.fullmatch(r"(\d+\.\d+)\.\d+(?:-[0-9A-Za-z.-]+)?", version)
    if not match:
        raise ValueError("非法API版本")
    source = Path(path) if path is not None else contract_path()
    contract = json.loads(source.read_text(encoding="utf-8"))
    if contract.get("schema_version") != 1 or contract.get("owner") != "rcmg-ffi":
        raise ValueError("WASM出站清单身份错误")
    profile = contract["profiles"].get(match[1])
    if profile is None:
        raise ValueError("此版本尚无审核过的WASM出站合同")
    names = []
    for kind in ("functions", "classes", "enums"):
        values = profile[kind]
        if not isinstance(values, list) or any(not isinstance(n,str) or not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", n) for n in values):
            raise ValueError("出站名称非法")
        names.extend(values)
    if len(names) != len(set(names)):
        raise ValueError("出站类别/名称重复")
    return {**profile, "exports": names, "profile": match[1], "contract_path": source}


def validate_declaration(declaration, profile, target):
    """同一版本的Web/Node必须有完全相同的已审核函数、类、枚举。"""
    for word, key in (("function", "functions"), ("class", "classes"), ("enum", "enums")):
        actual = set(re.findall(r"^export " + word + r" (\w+)\b", declaration, re.M))
        if word == "function":
            actual.discard("initSync")
        if actual != set(profile[key]):
            raise ValueError(f"{target}声明并非{profile['description_cn']}：{key}={sorted(actual)}")
