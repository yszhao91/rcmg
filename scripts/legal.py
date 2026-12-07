"""许可原文唯一选取规则与 npm 装配；只核来源字节，不替代法律审查。"""
import hashlib
import json
import re
from pathlib import Path, PurePosixPath


def license_file(path):
    """保留惯用原名及图标的前缀式署名，不把 copyright.svg 等图形当声明。"""
    name = path.name.upper()
    if path.suffix.lower() in {".rs", ".svg", ".png", ".jpg", ".ttf", ".otf", ".wasm"}:
        return False
    return (name.startswith(("LICENSE", "NOTICE", "COPYING", "COPYRIGHT", "THIRD_PARTY_NOTICES", "OFL"))
            # 成熟源码常把原名文本保存在licenses/；署名正文不能因文件名不含LICENSE而漏发。
            or (any(part.lower() == "licenses" for part in path.parts[:-1])
                and path.suffix.lower() in {"", ".txt", ".md", ".rst"})
            or re.search(r"(?:^|[.\-_])(?:LICENSE|COPYRIGHT)(?:[.\-_]|$)", name) is not None)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def relative_path(value):
    """跨 Windows/Unix 同义的相对路径；拒绝路径穿越、ADS、设备名及别名。"""
    if not isinstance(value, str) or not value or "\\" in value or ":" in value:
        raise ValueError("许可路径必须是安全 POSIX 相对路径")
    parts = value.split("/")
    if any(part in ("", ".", "..") or part.endswith((".", " ")) or
           re.search(r'[\x00-\x1f<>"|?*]', part) or
           re.fullmatch(r"(?:CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\..*)?", part, re.I)
           for part in parts):
        raise ValueError("许可路径含不安全段或平台别名")
    return PurePosixPath(value).as_posix()


def contained_bytes(root, relative):
    """解析后仍须在同一来源根内；允许内部链接，不允许链接逃逸。"""
    root = Path(root).resolve(strict=True)
    path = root / relative_path(relative)
    resolved = path.resolve(strict=True)
    if not resolved.is_relative_to(root) or not resolved.is_file():
        raise ValueError("许可来源链接越界或不是普通文件")
    return resolved.read_bytes()


def checked_hash(value):
    if not isinstance(value, str) or not re.fullmatch(r"[0-9a-fA-F]{64}", value):
        raise ValueError("需要明确的 SHA-256")
    return value.lower()


class Materials:
    """先完整核定内存清单，再由包 Owner 落盘，失败不会产生半份候选。"""
    def __init__(self):
        self.payloads, self.inputs, self.names = {}, [], set()

    def add(self, target, data, source, expected_hash, expected_bytes=None):
        target = relative_path(target)
        normalized = target.casefold()
        if any(normalized == other or normalized.startswith(other + "/") or
               other.startswith(normalized + "/") for other in self.names):
            raise ValueError("许可目标重复或文件/目录冲突")
        if sha(data) != checked_hash(expected_hash) or (
                expected_bytes is not None and len(data) != expected_bytes):
            raise ValueError("许可字节与来源 SHA/长度不符")
        self.names.add(normalized)
        self.payloads[target] = data
        self.inputs.append({"target": target, "source": source, "bytes": len(data), "sha256": sha(data)})


def source_materials(root, materials, extras):
    """只复制正式网站配方批准且 SOURCES 认证的原文件，保留相对目录。"""
    site_data = contained_bytes(root, "site.json")
    sources_data = contained_bytes(root, "SOURCES.json")
    site, sources = (json.loads(data.decode("utf-8-sig")) for data in (site_data, sources_data))
    selected = site["licenses"]
    if not isinstance(selected, list) or not {"LICENSE-MIT", "LICENSE-APACHE"}.issubset(selected):
        raise ValueError("网站许可清单缺少根双许可")
    records = {}
    for entry in sources["sources"]:
        path = relative_path(entry["path"])
        if path in records:
            raise ValueError("SOURCES 含重复目标")
        records[path] = entry

    def original(relative):
        relative = relative_path(relative)
        record = records.get(relative)
        if (record is None or record.get("transformed") is not False or
                checked_hash(record["sha256"]) != checked_hash(record["source_sha256"])):
            raise ValueError("许可必须由 SOURCES 认证为未变换原文")
        return contained_bytes(root, relative), record

    for path in selected:
        if not license_file(Path(relative_path(path))):
            raise ValueError("网站许可条目不属于原许可选取规则")
        data, record = original(path)
        materials.add("licenses/source/" + path, data, record["source"], record["sha256"])
        if path in ("LICENSE-MIT", "LICENSE-APACHE"):
            materials.add(path, data, record["source"], record["sha256"])
    for destination, source in extras:
        destination = "licenses/" + relative_path(destination)
        source = Path(source).resolve(strict=True)
        root_path = Path(root).resolve(strict=True)
        if not source.is_relative_to(root_path):
            raise ValueError("额外许可来源越界")
        relative = source.relative_to(root_path).as_posix()
        if not license_file(Path(relative)):
            raise ValueError("额外许可不是原许可文件")
        data, record = original(relative)
        materials.add(destination, data, record["source"], record["sha256"])
    return {"site_sha256": sha(site_data), "sources_sha256": sha(sources_data),
            "source_state": sources.get("source_state"), "source_commit": sources.get("source_commit"),
            "base_commit": sources.get("base_commit"), "source_license_count": len(selected)}


def registry_materials(path, expected_sha, expected_lock_sha, materials):
    """消费已审查的官方 metadata 闭包报告；不再维护一份 SPDX 或依赖表。"""
    path = Path(path)
    data = path.read_bytes()
    if sha(data) != checked_hash(expected_sha):
        raise ValueError("registry 许可报告 SHA 不符")
    report = json.loads(data.decode("utf-8-sig"))
    if (report.get("schema") != 1 or report.get("package") != "rcmg-ffi" or
            report.get("target_filter_asserted_by_caller") != "wasm32-unknown-unknown" or
            report.get("requested_features") != ["javascript"] or
            "javascript" not in report.get("root_resolved_features", []) or
            report.get("unresolved") != [] or
            checked_hash(report["cargo_lock_sha256"]) != checked_hash(expected_lock_sha)):
        raise ValueError("registry 许可报告目标/features/锁文件/未决项不满足发布候选合同")
    packages = report["packages"]
    if not any(p["name"] == "rcmg-ffi" and p["source"] is None for p in packages):
        raise ValueError("registry 许可报告缺少根包")
    count, identities = 0, set()
    for package in packages:
        identity = (package["name"], package["version"], package["source"])
        if identity in identities:
            raise ValueError("registry 许可报告包身份重复")
        identities.add(identity)
        source = package["source"]
        if source is None:
            if package.get("material_owner") != "existing_site_license_sources":
                raise ValueError("path 包许可归属未核定")
            continue
        if not source.startswith("registry+") or package.get("archive_verified") is not True:
            raise ValueError("registry 包未通过锁定归档核验")
        checked_hash(package["checksum"])
        prefix = f"registry/{package['name']}-{package['version']}-{sha(source.encode('utf-8'))[:12]}/"
        files = package.get("files")
        if not files or not any(f["kind"] != "inline_attribution_source" for f in files):
            raise ValueError("registry 包缺少原许可材料")
        for item in files:
            relative = relative_path(item["path"])
            original = relative_path(item["original_path"])
            if relative != prefix + original:
                raise ValueError("registry 材料目录不属于报告中的包身份")
            materials.add("licenses/" + relative, contained_bytes(path.parent, relative),
                          f"{package['name']} {package['version']}/{original}", item["sha256"], item["bytes"])
        count += 1
    materials.add("licenses/registry-licenses.json", data, "registry-licenses.json", expected_sha)
    return {"registry_report_sha256": sha(data), "cargo_lock_sha256": checked_hash(expected_lock_sha),
            "metadata_sha256": checked_hash(report["metadata_sha256"]), "registry_package_count": count,
            "registry_runtime_count": report["registry_runtime_count"], "limitations": report["limitations"]}


def npm_materials(root, registry_report, registry_report_sha256, expected_lock_sha256, extras=()):
    """可复用的只读装配输入：正式源目录、报告、外部核定报告与锁文件 SHA。"""
    materials = Materials()
    source = source_materials(root, materials, extras)
    registry = registry_materials(registry_report, registry_report_sha256, expected_lock_sha256, materials)
    return materials.payloads, materials.inputs, {**source, **registry}
