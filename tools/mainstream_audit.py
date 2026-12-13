"""核对并检索主流能力审查；不把接口、检索命中或演示数当成算法验收。"""
import argparse
import json
from collections import Counter
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "docs/architecture/mainstream-audit.json"
PAGE = DATA.with_suffix(".md")
LABELS = {
    "implemented": "实现存在", "partial": "部分/有缺口", "candidate": "冻结候选",
    "not_located": "未定位公共实现", "placeholder": "占位计算", "needs_audit": "待深入核实",
}


def load():
    """核对原Owner、来源、依赖及相关示例；不能静默丢掉不合法条目。"""
    data = json.loads(DATA.read_text(encoding="utf-8"))
    items = data["items"]
    ids = {item["id"] for item in items}
    if len(ids) != len(items) or len(items) != data["entries_count"]:
        raise ValueError("检查项身份重复或计数不一致")
    owners = {p.parent.name for p in (ROOT / "crates").glob("*/Cargo.toml")}
    examples = json.loads((ROOT / "docs/examples/catalog.json").read_text(encoding="utf-8"))
    example_ids = {item["id"] for item in examples["examples"]}
    references = {item["id"] for item in data["references"]}
    groups = {item["id"] for item in data["contracts"]}
    for contract in data["contracts"]:
        if contract["design_status"] != "specified_not_implemented_by_this_audit":
            raise ValueError("本轮接口设计不能登记为算法完成")
        if not all(contract["public_api_design"].get(key) for key in ["entrypoints", "inputs", "outputs"]):
            raise ValueError(f"接口缺输入/结果：{contract['id']}")
    for item in items:
        if (item["owner"] not in owners or item["status"] not in LABELS
                or item["priority"] not in {"P0", "P1", "P2", "P3"}
                or item["contract_group"] not in groups):
            raise ValueError(f"Owner/状态/优先级/合同未登记：{item['id']}")
        if not set(item["depends_on"]) <= ids or not set(item["demo_ids"]) <= example_ids:
            raise ValueError(f"依赖/相关示例不存在：{item['id']}")
        if not set(item["benchmark_refs"]) <= references:
            raise ValueError(f"外部基准未登记：{item['id']}")
        for source in item["sources"]:
            path = (ROOT / source["path"]).resolve()
            if source["root"] != "rcmg" or not path.is_relative_to(ROOT) or not path.exists():
                raise ValueError(f"来源缺失或越界：{item['id']} {source}")
    pending = {item["id"]: set(item["depends_on"]) for item in items}
    while pending:
        ready = {key for key, dependencies in pending.items() if not dependencies}
        if not ready:
            raise ValueError("检查项依赖存在循环")
        pending = {key: value - ready for key, value in pending.items() if key not in ready}
    if {item["owner"] for item in items} != owners:
        raise ValueError("存在未覆盖的Owner；不能因缺示例漏掉模块")
    graph = {owner: set(deps) for owner, deps in data["runtime_dependencies"].items()}
    for owner, dependency in data["proposed_runtime_dependencies"]:
        graph[owner].add(dependency)
    for owner, dependency in data["forbidden_dependency_directions"]:
        if dependency in graph[owner]:
            raise ValueError(f"禁止的依赖方向：{owner} → {dependency}")
    while graph:
        ready = {key for key, deps in graph.items() if not deps}
        if not ready:
            raise ValueError("接口方案将引入运行依赖循环")
        graph = {key: deps - ready for key, deps in graph.items() if key not in ready}
    return data


def render(data):
    """同一JSON生成紧凑入口和折叠详表，避免另维护相互矛盾的进度。"""
    items = data["items"]
    counts = Counter(item["status"] for item in items)
    by_id = {item["id"]: item for item in items}
    # 合同中的泛型、比较符是文字，不能让Markdown/Vue把它们当HTML标签。
    literal = lambda value: escape(value, quote=False).replace("|", r"\|")
    rows = ["# 主流能力、缺口与接口设计 / Mainstream capability audit", "",
            f"核对日期：{data['audit_date']}。本轮 {len(items)} 个检查项，覆盖27个Owner、10类问题。",
            "", "**本页是审计与设计快照，不是新算法交付。** 实现、测试、性能、绑定、演示和产品集成分开认定。",
            data["execution_policy"]["current"],
            "本清单不是全行业所有算法的穷尽证明，也不是函数数、强制新增算法数或完成率。原31项及cga.js逐方法对照与此交叠，不能相加。",
            "", "| 源码状态 | 检查项 | 含义 |", "| --- | ---: | --- |"]
    rows.extend(f"| {LABELS[key]} / {key} | {counts[key]} | {data['status_contract'][key]} |"
                for key in LABELS if counts[key])
    rows += ["", "审计基线不重跑全库。后续实现仅按各条目的实际证据更新，相关示例关系不是逐算法覆盖。",
             "", "## 先看这些结论", "",
             "- 经典MC、二维CDT、BVH/KD、QEM、线段距离、稀疏线代和前向一/二阶AD已有，不能重复列为全部缺失。",
             "- 体积密度ray march已有；通用SDF构建/安全步长命中、MC歧义处理、DC/DMC/Surface Nets及LOD缝合未交付。",
             f"- 普通点集DT（T02）：{LABELS[by_id['T02']['status']]}；同源Voronoi（T03）：{LABELS[by_id['T03']['status']]}。具体合同/验收见原条目，不能从CDT或宿主算法推断。",
             f"- 平面材料布尔（G09）：{LABELS[by_id['G09']['status']]}；偏移/笔划（G10）：{LABELS[by_id['G10']['status']]}。原边/孔/来源、数值域和性能限制分别见条目；Curve AD按独立条目核对。",
             "- 首批P0的修复与残留分别按B03/S01/P04/N11/S08记录；局部修复不关闭整族性能、平台、绑定或产品验收。",
             "", "## 目录与使用", "",
             "下面按问题展开；每项只指定一个主Owner。完整输入/结果/错误/预算/单位/寿命与宿主关系见",
             "[原权威架构的接口设计](../../RCMG_PROFESSIONAL_MATH_ARCHITECTURE.md#mainstream-contract-design)。",
             "[机器清单](mainstream-audit.json)是本页唯一事实源；可在本仓运行：", "",
             "```text", "python tools/mainstream_audit.py Voronoi",
             "python tools/mainstream_audit.py --status not_located --priority P1",
             "python tools/mainstream_audit.py --check", "```", "",
             "## P0：先纠正已知错误与误导接口", ""]
    for item in items:
        if item["priority"] == "P0":
            rows.append(f"- **{item['id']} {item['title']}**：{item['findings']}")
    rows += ["", "P0是下阶段算法修复顺序，本轮不靠修掉少量错误冒充全面补齐。", "",
             "## 按问题查看全部检查项", ""]
    for category in dict.fromkeys(item["category"] for item in items):
        selected = [item for item in items if item["category"] == category]
        rows += [f"<details><summary>{category} · {len(selected)}项</summary>", "",
                 '<div class="rcmg-audit-table">', "",
                 "| 编号 / Owner | 能力与原入口 | 状态 | 缺口、边界及顺序 |", "| --- | --- | --- | --- |"]
        for item in selected:
            source = "../../" + item["sources"][0]["path"]
            rows.append(f"| {item['id']} · `{item['owner']}` | [{literal(item['title'])}]({source}) | "
                        f"{LABELS[item['status']]} | {item['priority']} · {literal(item['findings'])} |")
        rows += ["", "</div>", "", "</details>", ""]
    rows += ["## 公共合同设计", "",
             "以下是设计合同，不是新可调用函数；不创建新crate、不导出todo/空结果实现。所有检查项已追到其中一组，原权威规划继续约束依赖与迁移。", ""]
    for contract in data["contracts"]:
        rows += [f"<details><summary>{contract['title']} · {contract['id']}</summary>", ""]
        for label, key in [("职责", "owners"), ("原数据与必要扩展", "reuse_data"),
                           ("入口与关系", "operations"), ("精度、单位与合法域", "domain_units"),
                           ("结果、错误、寿命与预算", "outcome_lifetime_budget")]:
            rows += [f"**{label}**：{literal(contract[key])}", ""]
        api = contract["public_api_design"]
        rows += [f"**设计入口**：{literal(api['entrypoints'])}", "",
                 f"**输入**：{literal(api['inputs'])}", "", f"**结果**：{literal(api['outputs'])}", ""]
        rows += ["</details>", ""]
    rows += ["## 下一阶段顺序", ""]
    rows.extend(f"{stage['stage'] + 1}. {stage['scope']}" for stage in data["next_stage_order"])
    rows += ["", "## 证据与边界", "",
             f"全仓检索范围为{data['source_file_search_count']:,}个Git跟踪Rust/WGSL生产路径文件；内联或部分测试目录可能命中，已对关键命中读正文与Owner导出。",
             "零命中仅支持“所审范围未定位”，不是不存在任何等价实现的数学证明。算法族分类、源码审查和真正跑通分别记录。",
             "条目数只表示此清单边界；新增主流语义项应先补入同一清单，替代后端不自动变成强制工作包。",
             "", "## 参考基准", ""]
    rows.extend(f"- [{ref['name']}]({ref['url']})：{ref['version']}。" for ref in data["references"])
    rows += ["", "## English reading note", "",
             "This is a bounded, source-reviewed capability checklist, not a claim of complete mathematical coverage or production readiness. "
             "Status counts describe semantic checks rather than functions or required backends. Existing implementations, partial contracts, "
             "frozen candidates, placeholders and unlocated public APIs are distinguished. Runtime, performance, binding and demo evidence remain independent."]
    return "\n".join(rows) + "\n"


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("terms", nargs="*")
    parser.add_argument("--status", choices=LABELS)
    parser.add_argument("--priority", choices=["P0", "P1", "P2", "P3"])
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args(argv)
    data = load()
    text = render(data)
    if args.write:
        PAGE.write_text(text, encoding="utf-8", newline="\n")
    if args.check:
        if PAGE.read_text(encoding="utf-8") != text:
            raise ValueError("审查页面与机器清单不一致，请执行 --write")
        print(json.dumps({"status": "passed", "entries": len(data["items"]),
                          "owners": data["owner_crate_count"],
                          "counts": dict(Counter(i["status"] for i in data["items"]))}, ensure_ascii=False))
        return 0
    terms = [term.casefold() for term in args.terms]
    for item in data["items"]:
        if args.status and item["status"] != args.status:
            continue
        if args.priority and item["priority"] != args.priority:
            continue
        searchable = json.dumps(item, ensure_ascii=False).casefold()
        if all(term in searchable for term in terms):
            print(json.dumps(item, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
