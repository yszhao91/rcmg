"""从已生成的 wasm-bindgen 两种产物准备 npm 候选；不编译、安装或发布。"""
import argparse
import hashlib
import json
import re
from pathlib import Path

if __package__:
    from .legal import npm_materials
    from .npm_api import surface, validate_declaration
else:
    from legal import npm_materials
    from npm_api import surface, validate_declaration

TEMPLATES = Path(__file__).with_name("npm_templates")
DEFAULT_VERSION = "0.4.0"


def sha(data):
    return hashlib.sha256(data).hexdigest()


def json_bytes(value):
    return (json.dumps(value, ensure_ascii=False, indent=2) + "\n").encode("utf-8")


def identity(name, version):
    """只接受可审阅的包名/版本，不将用户输入拼成命令或文件路径。"""
    if not re.fullmatch(r"(?:@[a-z0-9][a-z0-9._-]*/)?[a-z0-9][a-z0-9._-]*", name):
        raise ValueError("非法 npm 包名")
    if len(name) > 214 or not re.fullmatch(r"\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?", version):
        raise ValueError("非法 npm 名称长度或版本")


def entrypoints():
    node = {"types": "./node/index.d.ts", "import": "./node/index.mjs", "require": "./node/rcmg_ffi.js"}
    web = {"types": "./web/index.d.ts", "default": "./web/rcmg_ffi.js"}
    return {".": {"node": node, "default": web}, "./node": node, "./web": web,
            "./web/rcmg_ffi_bg.wasm": "./web/rcmg_ffi_bg.wasm", "./package.json": "./package.json",
            "./api-surface.json": "./API_SURFACE.json"}


def prepare(web: Path, node: Path, legal: Path, output: Path, *, name="@xort/rcmg",
            version=DEFAULT_VERSION, build_note, registry_report: Path,
            registry_report_sha256: str, expected_lock_sha256: str, extra_legal=()):
    """可供导出器/CI调用；新目录只写白名单字节，并保留各生成产物独立SHA。"""
    identity(name, version)
    api = surface(version)
    if output.exists():
        raise ValueError("输出必须为尚不存在的新目录，禁止覆盖旧候选")
    if not build_note.strip():
        raise ValueError("必须说明产物构建来源及未验边界")
    payloads, inputs = {}, []
    for target, directory in (("web", web), ("node", node)):
        declaration = (directory / "rcmg_ffi.d.ts").read_text(encoding="utf-8")
        validate_declaration(declaration, api, target)
        for suffix in (".js", ".d.ts", "_bg.wasm", "_bg.wasm.d.ts"):
            source = directory / ("rcmg_ffi" + suffix)
            data = source.read_bytes()
            if suffix == "_bg.wasm" and not data.startswith(b"\x00asm\x01\x00\x00\x00"):
                raise ValueError(f"不是 WASM v1 产物：{source}")
            destination = f"{target}/{source.name}"
            payloads[destination] = data
            inputs.append({"target": destination, "source": source.name, "generator_target": target,
                           "bytes": len(data), "sha256": sha(data)})
    # 原生CommonJS文件保持原字节/文件名，仅用子目录package类型声明限定解析。
    payloads["node/package.json"] = json_bytes({"type": "commonjs"})
    payloads["node/index.mjs"] = ("// 仅复用同一 CommonJS/WASM 实例，不复制计算或初始化。\n"
                                 "export { " + ", ".join(api["exports"]) + " } from './rcmg_ffi.js';\n").encode("utf-8")
    # 保留原生成d.ts字节，只用类型入口引入标准Disposable库，不让ES2022消费者
    # 因新拥有型对象的Symbol.dispose声明报错；不手写另一套类/方法类型。
    types='/// <reference lib="esnext.disposable" />\nexport * from "./rcmg_ffi.js";\n'
    payloads["node/index.d.ts"] = types.encode("utf-8")
    payloads["web/index.d.ts"] = (types+'export { default } from "./rcmg_ffi.js";\n').encode("utf-8")
    payloads["API_SURFACE.json"] = json_bytes({"owner":"rcmg-ffi","profile":api["profile"],
        **{k:api[k] for k in ("functions","classes","enums")},
        "owner_manifest_sha256":sha(api["contract_path"].read_bytes())})
    legal_payloads, legal_inputs, legal_evidence = npm_materials(
        legal, registry_report, registry_report_sha256, expected_lock_sha256, extra_legal)
    payloads.update(legal_payloads)
    inputs.extend(legal_inputs)
    guide = (TEMPLATES / "README.release2.md").read_text(encoding="utf-8") if api["profile"] in ("0.2","0.3","0.4") else ""
    if api["profile"] in ("0.3", "0.4"):
        guide += (TEMPLATES / "README.release3.md").read_text(encoding="utf-8")
    readme=(TEMPLATES / "README.md").read_text(encoding="utf-8").replace("@RELEASE2_GUIDE@",guide)
    payloads["README.md"] = readme.replace("@PACKAGE@", name).replace("@VERSION@", version).replace("@API_SCOPE_CN@",api["description_cn"]).replace("@API_SCOPE_EN@",api["description_en"]).encode("utf-8")
    payloads["package.json"] = json_bytes({
        "name": name, "version": version, "description": "RCMG Rust/WASM 数学与几何接口：" + api["description_cn"],
        "type": "module", "private": True, "license": "MIT OR Apache-2.0",
        "main": "./node/rcmg_ffi.js", "module": "./web/rcmg_ffi.js", "types": "./web/index.d.ts",
        "exports": entrypoints(), "files": ["web/", "node/", "licenses/", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "PROVENANCE.json", "API_SURFACE.json"],
        "repository": {"type": "git", "url": "https://github.com/yszhao91/rcmg.git"}})
    # 原材料与输入身份可复验；法律批准、账号权限及最终构建仍由发布门禁核定。
    payloads["PROVENANCE.json"] = json_bytes({"schema_version": 1, "package": name, "version": version,
        "build_note": build_note, "api_coverage": api["exports"], "api_categories": {k:api[k] for k in ("functions","classes","enums")}, "api_profile":api["profile"], "source_artifacts": inputs,
        "legal_evidence": legal_evidence, "scope_ownership_verified": False, "publication_ready": False,
        "remaining_release_checks": ["核验npm名称/scope归属与版本", "审阅已封装的原许可与闭包局限", "对齐最终提交、构建及消费者证据"],
        "files": [{"path": path, "bytes": len(data), "sha256": sha(data)} for path, data in sorted(payloads.items())]})
    output.mkdir(parents=True)
    for path, data in payloads.items():
        destination = output / path
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(data)
    return {"output": str(output.resolve()), "files": len(payloads), "bytes": sum(map(len, payloads.values())),
            "name": name, "version": version, "publication_ready": False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("web", "node", "legal", "output"):
        parser.add_argument("--" + key, type=Path, required=True)
    parser.add_argument("--name", default="@xort/rcmg")
    parser.add_argument("--registry-report", type=Path, required=True)
    parser.add_argument("--registry-report-sha256", required=True)
    parser.add_argument("--expected-lock-sha256", required=True)
    parser.add_argument("--version", default=DEFAULT_VERSION)
    parser.add_argument("--build-note", required=True)
    parser.add_argument("--extra-legal", action="append", default=[], metavar="RELATIVE_PATH=SOURCE")
    args = parser.parse_args()
    extras = [item.split("=", 1) for item in args.extra_legal]
    if any(len(item) != 2 for item in extras):
        parser.error("--extra-legal 需要 NAME=PATH")
    print(json.dumps(prepare(args.web, args.node, args.legal, args.output, name=args.name,
                            version=args.version, build_note=args.build_note, extra_legal=extras,
                            registry_report=args.registry_report, registry_report_sha256=args.registry_report_sha256,
                            expected_lock_sha256=args.expected_lock_sha256), ensure_ascii=False))


if __name__ == "__main__":
    main()
