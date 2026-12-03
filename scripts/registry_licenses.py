"""消费 Cargo 官方 metadata 收集锁定依赖原许可；不自行解析 feature/cfg 或发布包。"""
import argparse
import hashlib
import json
import re
import tarfile
import tomllib
from pathlib import Path

if __package__:
    from .legal import license_file
else:
    from legal import license_file


def digest(data):
    return hashlib.sha256(data).hexdigest()


def dependency_roles(metadata, package, features):
    """仅沿 Cargo 已解析的 opaque ID 遍历；宿主工具不能计作 WASM 运行时。"""
    packages = {p["id"]: p for p in metadata["packages"]}
    roots = [p for p in packages.values() if p["name"] == package]
    if len(roots) != 1 or not metadata.get("resolve"):
        raise ValueError("需要唯一根包及完整 resolve；不得使用 --no-deps")
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    root = roots[0]["id"]
    if not set(features).issubset(nodes[root]["features"]):
        raise ValueError("metadata 根包未启用所需 features")
    roles, todo = {}, [(root, "runtime")]
    while todo:
        identity, role = todo.pop()
        if role in roles.get(identity, set()):
            continue
        roles.setdefault(identity, set()).add(role)
        for dep in nodes[identity]["deps"]:
            child = packages[dep["pkg"]]
            proc_macro = any("proc-macro" in t["kind"] for t in child["targets"])
            for kind in dep["dep_kinds"]:
                if kind["kind"] == "dev":
                    continue
                if kind["kind"] not in (None, "build"):
                    raise ValueError("未知依赖种类，不能静默漏项")
                host = role == "build" or kind["kind"] == "build" or proc_macro
                todo.append((child["id"], "build" if host else "runtime"))
    return packages, nodes, root, roles


def material_kind(path, read_bytes):
    """文件名规则只有原网站 Owner 一份；源内署名只作保守证据选取。"""
    if license_file(path):
        return "license_or_notice"
    if path.suffix.lower() in {".rs", ".c", ".h", ".cpp", ".s"}:
        text = read_bytes().decode("utf-8", errors="replace")
        if re.search(r"Copyright|SPDX-(?:License-Identifier|FileCopyrightText)", text, re.I):
            return "inline_attribution_source"
    return None


def original_materials(directory, declared):
    """许可证选取复用网站 Owner；源内署名保留原文件，避免重写版权正文。"""
    materials = {}
    for path in directory.rglob("*"):
        if not path.is_file():
            continue
        if not path.resolve().is_relative_to(directory.resolve()):
            raise ValueError(f"第三方源路径越界：{path.name}")
        kind = material_kind(path, path.read_bytes)
        if kind:
            materials[path.relative_to(directory).as_posix()] = kind
    if declared:
        path = (directory / declared).resolve()
        if not path.is_relative_to(directory.resolve()) or not path.is_file():
            raise ValueError("声明的 license_file 缺失或越界")
        materials[path.relative_to(directory.resolve()).as_posix()] = "declared_license_file"
    if not any(kind != "inline_attribution_source" for kind in materials.values()):
        raise ValueError("缺少第三方原 LICENSE/NOTICE，不能只凭 SPDX 字符串生成许可")
    return materials


def registry_materials(package, locked):
    """原 .crate SHA 对应 Cargo.lock；复制字节还须等于该归档中的原文件。"""
    name, version, source = (package[k] for k in ("name", "version", "source"))
    if not re.fullmatch(r"[A-Za-z0-9_.+\-]+", name + version):
        raise ValueError("不安全的包名/版本目录")
    matches = [p for p in locked if (p["name"], p["version"], p.get("source")) == (name, version, source)]
    if len(matches) != 1 or not matches[0].get("checksum"):
        raise ValueError(f"锁文件无法唯一认证 registry 包：{name} {version}")
    directory = Path(package["manifest_path"]).parent
    archive = directory.parent.parent.parent / "cache" / directory.parent.name / f"{name}-{version}.crate"
    if not archive.is_file() or digest(archive.read_bytes()) != matches[0]["checksum"]:
        raise ValueError(f"缺少或不匹配锁定 .crate：{name} {version}")
    materials = original_materials(directory, package.get("license_file"))
    prefix = f"registry/{name}-{version}-{digest(source.encode('utf-8'))[:12]}"
    files, payloads = [], {}
    with tarfile.open(archive, "r:gz") as tar:
        # 归档还提供完整候选清单，防止解压缓存少了一个许可或署名文件却假称完整。
        for member in tar.getmembers():
            if member.isfile() and material_kind(Path(member.name), lambda: tar.extractfile(member).read()):
                relative = Path(member.name).relative_to(f"{name}-{version}").as_posix()
                if relative not in materials:
                    raise ValueError(f"缓存漏掉归档原许可/署名：{name}/{relative}")
        archived_manifest = tomllib.loads(tar.extractfile(f"{name}-{version}/Cargo.toml").read().decode("utf-8"))["package"]
        if any(archived_manifest.get(key) != package.get(key) for key in ("name", "version", "license")):
            raise ValueError("metadata 包身份/许可与锁定归档不符")
        for relative, kind in sorted(materials.items()):
            member = tar.getmember(f"{name}-{version}/{relative}")
            if not member.isfile():
                raise ValueError("归档许可不是普通文件")
            original = tar.extractfile(member).read()
            if original != (directory / relative).read_bytes():
                raise ValueError(f"缓存许可与锁定归档不符：{name}/{relative}")
            destination = f"{prefix}/{relative}"
            payloads[destination] = original
            files.append({"path": destination, "original_path": relative, "kind": kind,
                          "sha256": digest(original), "bytes": len(original)})
    return {"checksum": matches[0]["checksum"], "archive_verified": True, "files": files}, payloads


def prepare(metadata_path, lock_path, output, *, target, features=("javascript",), package="rcmg-ffi"):
    """生成新的证据目录；target 来自调用方记录，metadata 本身不内嵌目标命令。"""
    if output.exists():
        raise ValueError("证据输出已存在，不覆盖原件")
    if target != "wasm32-unknown-unknown":
        raise ValueError("本发布核查只接受 wasm32-unknown-unknown")
    metadata_bytes, lock_bytes = metadata_path.read_bytes(), lock_path.read_bytes()
    metadata = json.loads(metadata_bytes.decode("utf-8-sig"))
    locked = tomllib.loads(lock_bytes.decode("utf-8-sig"))["package"]
    packages, nodes, root, roles = dependency_roles(metadata, package, features)
    records, payloads, unresolved = [], {}, []
    for identity in sorted(roles):
        current = packages[identity]
        record = {key: current.get(key) for key in ("name", "version", "source", "license", "repository")}
        record.update(roles=sorted(roles[identity]), features=nodes[identity]["features"])
        source = current["source"]
        if source is None:
            record["material_owner"] = "existing_site_license_sources"
        elif source.startswith("registry+"):
            details, originals = registry_materials(current, locked)
            record.update(details)
            payloads.update(originals)
        else:
            unresolved.append(f"非 registry 依赖须另核原来源：{current['name']} {source}")
        records.append(record)
    report = {
        "schema": 1, "publication_ready": False, "package": package,
        "metadata_sha256": digest(metadata_bytes), "cargo_lock_sha256": digest(lock_bytes),
        "target_filter_asserted_by_caller": target, "requested_features": list(features),
        "root_resolved_features": nodes[root]["features"], "packages": records,
        "registry_runtime_count": sum((p["source"] or "").startswith("registry+") and "runtime" in p["roles"] for p in records),
        "unresolved": unresolved,
        "limitations": [
            "依据 Cargo 已解析的目标依赖图；不自行解析 cfg/features，也不证明链接器裁剪后的字节级归属。",
            "metadata 不记录调用参数；调用方须保存官方命令、stderr 与锁文件前后 SHA。",
            "宿主 build/proc-macro 单独标记；目标过滤后的宿主闭包不等同完整主机构建依赖审计。",
            "path 包许可沿原 site.json/SOURCES.json 归属，不在此另造 SPDX 策略清单。",
            "源码内署名按文本线索保留完整原文件；不保证发现所有形式的法律义务，不作为法律批准。",
            "还需同制品构建身份、正式源闭包许可、账户权限、版本可用性及最终 tarball 消费验收。",
        ],
    }
    for relative, data in payloads.items():
        destination = output / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(data)
    output.mkdir(parents=True, exist_ok=True)
    (output / "registry-licenses.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--metadata", type=Path, required=True)
    parser.add_argument("--lock", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--target", required=True)
    args = parser.parse_args()
    result = prepare(args.metadata, args.lock, args.output, target=args.target)
    print(json.dumps({"packages": len(result["packages"]), "registry_runtime_count": result["registry_runtime_count"],
                      "unresolved": result["unresolved"], "publication_ready": False}, ensure_ascii=False))


if __name__ == "__main__":
    main()
