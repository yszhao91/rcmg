#!/usr/bin/env python3
"""校验唯一示例目录并生成摘要；不执行 Cargo、网络请求或算法。"""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import sys
import tomllib
from examples_groups import render_problem_groups, validate_problem_groups
from examples_runtime import validate_runtime

ROOT = Path(__file__).resolve().parents[1]
CATALOG = ROOT / "docs/examples/catalog.json"
README = ROOT / "docs/examples/README.md"
LAYOUT = "standalone"
STAGES = ("rust_compile", "rust_native", "wasm_compile", "wasm_run",
          "visual_interaction", "pages_online")
LABELS = ("Rust 编译", "Rust 运行", "WASM 编译", "WASM 实际运行", "可视化交互", "线上")
STATUS = {"not_verified": "未验", "passed": "通过", "failed": "失败",
          "blocked": "阻碍", "not_applicable": "不适用"}


def read_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def manifest(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def resolve(ref: dict) -> Path | None:
    """仅解析声明的根；导出后原 Xor 验收附件可不随库分发。"""
    name, value = ref["root"], ref["path"]
    path = Path(value)
    if path.is_absolute() or ".." in path.parts or "\\" in value:
        raise ValueError(f"不允许绝对路径/越级/反斜线：{value}")
    if name == "rcmg":
        return ROOT / path
    if name != "xor":
        raise ValueError(f"未知路径根：{name}")
    if LAYOUT == "xor":
        return ROOT.parent / path
    if value.startswith("examples/oss-rcmg-"):
        return ROOT / path
    return None


def existing(ref: dict, required: bool = True, *, evidence: bool = False) -> None:
    path = resolve(ref)
    if path is None and required and not evidence:
        raise ValueError(f"源文件没有独立导出映射：{ref}")
    if path is not None and required and not path.is_file():
        raise ValueError(f"路径不存在：{path}")


def cargo_examples(manifest_path: Path) -> dict[str, str]:
    """按 Cargo 自动发现及显式 example 条目核对；不把 tests/bench 算示例。"""
    data, targets = manifest(manifest_path), {}
    directory = manifest_path.parent
    if data["package"].get("autoexamples", True):
        for path in sorted((directory / "examples").glob("*.rs")):
            targets[path.stem] = path.relative_to(ROOT).as_posix()
        for path in sorted((directory / "examples").glob("*/main.rs")):
            targets[path.parent.name] = path.relative_to(ROOT).as_posix()
    for item in data.get("example", []):
        name = item["name"]
        default = f"examples/{name}.rs"
        path = directory / item.get("path", default)
        if "path" not in item and not path.exists():
            path = directory / f"examples/{name}/main.rs"
        targets[name] = path.relative_to(ROOT).as_posix()
    return targets


def validate(data: dict) -> None:
    if data["schema_version"] != 1:
        raise ValueError("未知 schema_version")
    workspace = manifest(ROOT / "Cargo.toml")
    if LAYOUT == "xor" and (
        "xor-export" in workspace["workspace"].get("metadata", {})
        or (ROOT.parent / "rcmg").resolve() != ROOT
        or not (ROOT.parent / "process").is_dir()
    ):
        raise ValueError("--layout xor 只用于原 Xor 源树，不能用于独立导出")
    packages = {manifest(ROOT / p / "Cargo.toml")["package"]["name"]: p
                for p in workspace["workspace"]["members"]}
    groups = data["capability_groups"]
    validate_problem_groups(data)
    validate_runtime(data, ROOT)
    names = [g["id"] for g in groups]
    if len(set(names)) != len(names) or set(names) != set(packages):
        raise ValueError("模块目录必须与当前 workspace 子包一一对应")
    entries = data["examples"]
    library_ids = [c["id"] for c in data.get("library_checks", [])]
    if len(library_ids) != len(set(library_ids)):
        raise ValueError("包级验收 id 重复")
    ids = [entry["id"] for entry in entries]
    if len(set(ids)) != len(ids):
        raise ValueError("示例 id 重复")
    identities, actual = set(), {}
    for e in entries:
        existing(e["source"], e["source_present"])
        for key in ("binding_source", "binding_implementation", "host_source"):
            if key in e:
                existing(e[key])
        for ref in e.get("binding_sources", []):
            existing(ref)
        for ref in e.get("kernel_sources", []):
            existing(ref)
        if e.get("javascript_exports"):
            binding = "\n".join(resolve(ref).read_text(encoding="utf-8")
                                for ref in [e["binding_source"], *e.get("binding_sources", [])])
            for name in e["javascript_exports"]:
                if f"#[wasm_bindgen(js_name = {name})]" not in binding:
                    raise ValueError(f"{e['id']} 公开 JS 绑定不存在：{name}")
        for name in e["modules"] + e["support_modules"]:
            if name not in packages:
                raise ValueError(f"{e['id']} 引用未知模块 {name}")
        identity = (e["source"]["root"], e["source"]["path"], e.get("entry_selector", ""))
        if identity in identities:
            raise ValueError(f"重复示例入口：{e['id']}")
        identities.add(identity)
        url = e["visual_url"]
        if url and (url.startswith(("/", "http:", "https:")) or ".." in url.split("/")):
            raise ValueError(f"visual_url 须为站点根相对路径：{url}")
        for stage in STAGES:
            check = e["checks"][stage]
            if check["status"] not in STATUS or not check["scope"]:
                raise ValueError(f"{e['id']}/{stage} 缺少有效状态/范围")
            if "build_ref" in check and check["build_ref"] not in library_ids:
                raise ValueError(f"{e['id']}/{stage} 构建身份不存在")
            if check["status"] == "passed" and not check["evidence"]:
                raise ValueError(f"{e['id']}/{stage} 通过但缺少证据")
            for evidence in check["evidence"]:
                existing(evidence, evidence=True)
        if "cargo" in e:
            cargo = e["cargo"]
            existing(cargo["manifest"])
            cargo_path = resolve(cargo["manifest"])
            package = manifest(cargo_path)
            if package["package"]["name"] != cargo["package"]:
                raise ValueError(f"{e['id']} Cargo 包名不匹配")
            if not set(cargo["features"]).issubset(package.get("features", {})):
                raise ValueError(f"{e['id']} feature 不存在")
            if e["kind"] in ("rust_example", "performance_probe"):
                key = (cargo["package"], cargo["target"])
                if key in actual:
                    raise ValueError(f"重复 Cargo 目标：{key}")
                actual[key] = e["source"]["path"]
    discovered = {}
    for directory in [".", *packages.values()]:
        path = ROOT / directory / "Cargo.toml"
        package = manifest(path)["package"]["name"]
        discovered.update({(package, target): source
                           for target, source in cargo_examples(path).items()})
    if actual != discovered:
        raise ValueError(f"Rust example 目录遗漏/过时：实际={discovered}；目录={actual}")
    for g in groups:
        existing(g["source"])
        for ref in g.get("limitation_sources", []):
            existing(ref)
        existing({"root": "rcmg", "path": g["module_doc"]})
        expected = [e["id"] for e in entries if g["id"] in e["modules"]]
        if g["example_ids"] != expected:
            raise ValueError(f"{g['id']} 示例关联与 examples.modules 不一致")
    for check in data.get("library_checks", []):
        if check["status"] not in STATUS or not check["scope"]:
            raise ValueError(f"库级验收 {check['id']} 缺少有效状态/范围")
        if check["status"] == "passed" and not check["evidence"]:
            raise ValueError(f"库级验收 {check['id']} 通过但无证据")
        for evidence in check["evidence"]:
            existing(evidence, evidence=True)


def evidence_scope(data: dict) -> dict:
    """只报告本机文件是否可核；外部记录不冒充本次验收。"""
    checks = [c for e in data["examples"] for c in e["checks"].values()]
    checks += data.get("library_checks", [])
    refs = {(r["root"], r["path"]) for c in checks for r in c["evidence"]}
    external = sum(resolve({"root": root, "path": path}) is None for root, path in refs)
    return {"layout": LAYOUT, "local_evidence_files": len(refs) - external,
            "recorded_external": external, "executed_algorithm_checks": 0}


def summary(data: dict) -> dict:
    entries = data["examples"]
    return {
        "entries": len(entries), "subcrates": len(data["capability_groups"]),
        "cargo_examples": sum(e["kind"] in ("rust_example", "performance_probe") for e in entries),
        "performance_probes": sum(e["kind"] == "performance_probe" for e in entries),
        "web_labs": sum(e["kind"] == "web_lab" for e in entries),
        "rust_consumers": sum(e["kind"] == "rust_consumer" for e in entries),
        "no_direct_example": [g["id"] for g in data["capability_groups"] if not g["example_ids"]],
        "stages": {s: {state: sum(e["checks"][s]["status"] == state for e in entries)
                       for state in STATUS} for s in STAGES},
    }


def render(data: dict) -> str:
    stats = summary(data)
    lines = ["# RCMG 示例与验收目录", "",
             "<!-- 由 tools/examples_catalog.py render 生成；只编辑 catalog.json。 -->", "",
             "本目录覆盖真实示例入口、数据结构及算法的原模块归属。状态由原始证据登记，"
             "入口数不是具体算法覆盖率或生产成熟度；真实算法与结构须逐项关联示例，未覆盖不计完成。"
             "别名、错误和辅助接口不充当算法数量。", "",
             "唯一机器源是 [catalog.json](catalog.json)。"
             "[模块说明](../modules/README.md)、[架构](../../RCMG_PROFESSIONAL_MATH_ARCHITECTURE.md)"
             "及 [Rust/WASM 合同](../WEB_AND_RUST_USAGE.md) 继续各自管理原职责。", "",
             "## 计数边界", ""]
    lines += [f"- {rule}。" for rule in data["counting_rules"]]
    lines += ["", f"当前 {stats['entries']} 条入口：{stats['cargo_examples']} 个 Cargo Rust 示例"
              f"（其中 {stats['performance_probes']} 个性能测量程序）、"
              f"{stats['rust_consumers']} 个独立 Rust 消费者、{stats['web_labs']} 个 Web 算法实验室。"
              f"{stats['subcrates']} 个子库中 {len(stats['no_direct_example'])} 个尚无直接示例；已有例子也只覆盖所列合同。",
              "", "## 分阶段进度", "",
              "下表通过只表示证据所测快照。Rust 编译与实际运行分开；库级 WASM check 不自动计入示例。"
              "相同日志可以支撑多个入口，但不重复加总测试数量。", "",
              "| 阶段 | 通过 | 未验 | 失败 | 阻碍 | 不适用 |",
              "| --- | ---: | ---: | ---: | ---: | ---: |"]
    for stage, label in zip(STAGES, LABELS):
        counts = stats["stages"][stage]
        lines.append(f"| {label} | " + " | ".join(str(counts[s]) for s in
                     ("passed", "not_verified", "failed", "blocked", "not_applicable")) + " |")
    lines += ["", "## 共享构建与验收边界", "",
              "下列包级测试与制品共享计数，不累加成各示例的测试数量。", ""]
    for check in data.get("library_checks", []):
        lines.append(f"- `{check['id']}`（{STATUS[check['status']]}）：{check['scope']}")
        if artifact := check.get("artifact"):
            lines.append(f"  制品 SHA256 `{artifact['sha256']}`，{artifact['bytes']} 字节。")
    lines += render_problem_groups(data)
    lines += ["", "## 示例入口", "", "状态顺序：Rust 编译 / Rust 运行 / WASM 编译 / WASM 运行 / 交互 / 线上。",
              "", "| ID / 标题 | 类型 | 直接模块 | 六阶段状态 |", "| --- | --- | --- | --- |"]
    for e in data["examples"]:
        states = " / ".join(STATUS[e["checks"][s]["status"]] for s in STAGES)
        lines.append(f"| `{e['id']}` · {e['title']} | `{e['kind']}` | "
                     + ", ".join(e["modules"]) + f" | {states} |")
    lines += ["", "## 数据结构与算法模块", "",
              "下表是原 Owner 的代表性入口导航，不复制算法实现、全仓符号索引或功能认证表。"
              "依赖模块使用 `support_modules` 记录；只有直接展示才进入 `example_ids`。", "",
              "| 模块 / 层 | 公共数据合同 | 算法入口 | 直接示例 / 缺口 |",
              "| --- | --- | --- | --- |"]
    for g in data["capability_groups"]:
        examples = ", ".join(f"`{i}`" for i in g["example_ids"]) or "**缺少直接示例**"
        lines.append(f"| [{g['id']}](../../{g['module_doc']}) / {g['layer']} | "
                     f"{g['data_structures']} | {g['algorithm_entrypoints']} | {examples} |")
    lines += ["", "## 路径与维护", "",
              "`source.root=rcmg` 以独立库根为基准；在 Xor 源树中对应 `rcmg/`。"
              "`source.root=xor` 以 Xor 根为基准；独立导出时 `examples/oss-rcmg-*`"
              "搬入 RCMG 根的同名 `examples/`。原始验收附件留在 Xor，未假装随库分发。", "",
              "`visual_url` 是部署站点根相对地址，可供 Pages 目录建立链接；"
              "有 URL 不等于已部署。所有线上状态仍须实际访问和交互证据。", "",
              "从独立 RCMG 根执行；默认 `standalone` 只查本包，绝不回溯 Xor 祖先目录：", "", "```text",
              "python tools/examples_catalog.py check", "python tools/examples_catalog.py summary",
              "python tools/examples_catalog.py render", "```", "",
              "从 Xor 源树根执行时必须显式指定布局：", "", "```text",
              "python rcmg/tools/examples_catalog.py check --layout xor",
              "python rcmg/tools/examples_catalog.py render --layout xor", "```", "",
              "独立导出不携带的 Xor 验收原件计为 `recorded_external`：保留历史状态和范围，"
              "但本机没有重新核验该证据。源文件、绑定、宿主与 Cargo 目标不能因此跳过。"
              "已带 `xor-export` 元数据的导出库禁止使用 `--layout xor` 借用外部文件。", "",
              "校验器核对 workspace、Cargo example 目标、重复入口、源文件、模块关联、"
              "证据路径及摘要一致性。它不执行 Cargo，不推断编译/运行结果，也不修改算法。"
              "源码或构建身份改变后，由实际验收者更新对应 checks，不能自动继承旧结果。", "",
              "新增示例先复用原数据结构和算法，以用户任务组合输入、输出、错误与交互；"
              "不要给每个函数另造一页。性能程序的 std::time/CLI 输出需要 Web 宿主适配，"
              "有界输入及 Worker 调度不能改变数值精度或用 JS 复制 Rust 内核。", ""]
    return "\n".join(lines)


def main() -> int:
    global LAYOUT
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("check", "render", "summary"))
    parser.add_argument("--layout", choices=("standalone", "xor"), default="standalone")
    args = parser.parse_args()
    LAYOUT = args.layout
    try:
        data = read_json(CATALOG)
        validate(data)
        text = render(data)
        if args.action == "render":
            README.write_text(text, encoding="utf-8")
        elif args.action == "check" and README.read_text(encoding="utf-8") != text:
            raise ValueError("README 已过时，请执行 render")
        print(json.dumps({**summary(data), "verification": evidence_scope(data)},
                         ensure_ascii=False, indent=2))
        return 0
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(f"目录校验失败：{error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
