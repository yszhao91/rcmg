"""从已生成的 wasm-bindgen 两种产物准备 npm 候选；不编译、安装或发布。"""
import argparse
import hashlib
import json
import re
from pathlib import Path

APIS = ("segmentClosestPair", "triangulatePolygon", "transformPoints4", "sampleBezier3",
        "queryBvh", "isolatePolynomialRoots", "samplePolynomial")
TEMPLATES = Path(__file__).with_name("npm_templates")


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
    node = {"types": "./node/rcmg_ffi.d.ts", "import": "./node/index.mjs", "require": "./node/rcmg_ffi.js"}
    web = {"types": "./web/rcmg_ffi.d.ts", "default": "./web/rcmg_ffi.js"}
    return {".": {"node": node, "default": web}, "./node": node, "./web": web,
            "./web/rcmg_ffi_bg.wasm": "./web/rcmg_ffi_bg.wasm", "./package.json": "./package.json"}


def prepare(web: Path, node: Path, legal: Path, output: Path, *, name="@yszhao91/rcmg",
            version="0.1.0-preview.1", build_note, extra_legal=()):
    """可供导出器/CI调用；新目录只写白名单字节，并保留各生成产物独立SHA。"""
    identity(name, version)
    if output.exists():
        raise ValueError("输出必须为尚不存在的新目录，禁止覆盖旧候选")
    if not build_note.strip():
        raise ValueError("必须说明产物构建来源及未验边界")
    payloads, inputs = {}, []
    for target, directory in (("web", web), ("node", node)):
        declaration = (directory / "rcmg_ffi.d.ts").read_text(encoding="utf-8")
        declared = set(re.findall(r"export function (\w+)\(", declaration)) - {"initSync"}
        if declared != set(APIS):
            raise ValueError(f"{target} 声明并非本包明确支持的七项API：{sorted(declared)}")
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
                                 "export { " + ", ".join(APIS) + " } from './rcmg_ffi.js';\n").encode("utf-8")
    for filename in ("LICENSE-MIT", "LICENSE-APACHE"):
        source = legal / filename
        payloads[filename] = source.read_bytes()
        inputs.append({"target": filename, "source": source.name,
                       "bytes": len(payloads[filename]), "sha256": sha(payloads[filename])})
    for filename, source in extra_legal:
        if not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]*", filename) or f"licenses/{filename}" in payloads:
            raise ValueError("额外许可目标必须是唯一的单文件名")
        data = Path(source).read_bytes()
        payloads[f"licenses/{filename}"] = data
        inputs.append({"target": f"licenses/{filename}", "source": Path(source).name,
                       "bytes": len(data), "sha256": sha(data)})
    payloads["README.md"] = (TEMPLATES / "README.md").read_text(encoding="utf-8").replace("@PACKAGE@", name).encode("utf-8")
    payloads["package.json"] = json_bytes({
        "name": name, "version": version, "description": "RCMG 七项有限 Rust/WASM 数学与几何接口",
        "type": "module", "private": True, "license": "MIT OR Apache-2.0",
        "main": "./node/rcmg_ffi.js", "module": "./web/rcmg_ffi.js", "types": "./web/rcmg_ffi.d.ts",
        "exports": entrypoints(), "files": ["web/", "node/", "licenses/", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "PROVENANCE.json"],
        "repository": {"type": "git", "url": "https://github.com/yszhao91/rcmg.git"}})
    # 此清单不能冒称链接依赖许可证审查完成，也不宣称scope发布权限已核验。
    payloads["PROVENANCE.json"] = json_bytes({"schema_version": 1, "package": name, "version": version,
        "build_note": build_note, "api_coverage": list(APIS), "source_artifacts": inputs,
        "scope_ownership_verified": False, "publication_ready": False,
        "remaining_release_checks": ["核验npm名称/scope归属与版本", "核验实际链接WASM依赖的第三方许可闭包", "对齐最终提交、构建及消费者证据"],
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
    parser.add_argument("--name", default="@yszhao91/rcmg")
    parser.add_argument("--version", default="0.1.0-preview.1")
    parser.add_argument("--build-note", required=True)
    parser.add_argument("--extra-legal", action="append", default=[], metavar="NAME=PATH")
    args = parser.parse_args()
    extras = [item.split("=", 1) for item in args.extra_legal]
    if any(len(item) != 2 for item in extras):
        parser.error("--extra-legal 需要 NAME=PATH")
    print(json.dumps(prepare(args.web, args.node, args.legal, args.output, name=args.name,
                            version=args.version, build_note=args.build_note, extra_legal=extras), ensure_ascii=False))


if __name__ == "__main__":
    main()
