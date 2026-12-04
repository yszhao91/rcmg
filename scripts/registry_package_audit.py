"""RCMG 独立导出物的只读发布审计；消费 Cargo metadata，不执行 Cargo 或发布。

可重复 --metadata 合并根 workspace 与独立 vendor 的官方 JSON。只核声明与记录字节，
不重写 feature/cfg/semver/glob/Rust 宏解析器；include 记录复用 SOURCES 原扫描结果。
Cargo 合同：https://doc.rust-lang.org/cargo/commands/cargo-metadata.html
"""
import argparse
import hashlib
import json
from graphlib import CycleError, TopologicalSorter
from pathlib import Path, PurePosixPath
import tomllib


def _digest(data):
    return hashlib.sha256(data).hexdigest()


class _Audit:
    def __init__(self, root, sources):
        self.root = root.resolve()
        self.sources, self.ledger, self.origins, self.checked, self.package_roots = sources, {}, {}, {}, {}
        self.report = {"schema_version": 1, "mode": "static-plan", "static_ready": False, "ready": False,
                       "packages": [], "blockers": [], "warnings": [], "publish_layers": [], "publish_order": [],
                       "verification": {"cargo_package_list": "not_verified", "cargo_package": "not_run",
                                        "dry_run": "not_run", "registry": "not_checked", "source_commit": "recorded_only",
                                        "macro_extraction": "recorded_export_scan", "version_requirements": "not_verified",
                                        "metadata_freshness": "caller_must_generate_for_this_snapshot"},
                       "source_commit": sources.get("source_commit"), "source_state": sources.get("source_state")}
        for entry in sources["sources"]:
            path = self.path(self.root / entry["path"])
            if path in self.ledger:
                raise ValueError("重复的 SOURCES 路径：" + entry["path"])
            self.ledger[path] = entry
            self.origins.setdefault(entry.get("source"), []).append(path)

    def issue(self, code, package=None, warning=False, **details):
        self.report["warnings" if warning else "blockers"].append({"code": code, "package": package, **details})

    def path(self, value):
        path = Path(value)
        resolved = path.resolve()
        if not resolved.is_relative_to(self.root):
            raise ValueError("路径越出独立导出根：" + str(path))
        if any(p.is_symlink() or getattr(p, "is_junction", lambda: False)() for p in [path, *path.parents]
               if p.is_relative_to(self.root)):
            raise ValueError("来源路径不能经过链接：" + str(path))
        return resolved

    def read(self, path):
        path = self.path(path)
        content = path.read_bytes()
        if path not in self.ledger or _digest(content) != self.ledger[path]["sha256"]:
            raise ValueError("文件缺少来源记录或字节已变化：" + str(path.relative_to(self.root)))
        entry = self.ledger[path]
        alias = self.sources.get("source_aliases", {}).get(path.relative_to(self.root).as_posix())
        if alias and (entry.get("source") != alias or entry.get("source_sha256") != entry["sha256"]):
            raise ValueError("原字节别名的来源身份不一致：" + str(path))
        self.checked[path] = _digest(content)
        return content

    def document(self, path):
        return tomllib.loads(self.read(path).decode("utf-8-sig"))

    def candidates(self):
        requested = set(self.sources["packages"])
        if len(requested) != len(self.sources["packages"]):
            raise ValueError("SOURCES 包身份重复")
        found = {}
        for path in self.ledger:
            if path.name != "Cargo.toml":
                continue
            document = self.document(path)
            package = document.get("package", {})
            if package:
                self.package_roots[path.parent] = package["name"]
            name = original = package.get("name")
            fork = package.get("metadata", {}).get("rcmg-fork")
            if fork:
                upstream = self.document(path.parent / fork["upstream-manifest"])
                original = upstream["package"]["name"]
            if original not in requested:
                continue
            if original in found or any(name == p[1]["package"]["name"] for p in found.values()):
                raise ValueError("公开包身份不唯一：" + str(name))
            found[original] = (path, document)
        if set(found) != requested:
            raise ValueError("SOURCES 公开包清单不完整：" + ", ".join(sorted(requested - set(found))))
        return found

    def package(self, path, document, data, workspace):
        name, directory = data["name"], path.parent
        own = document["package"]
        inherited = self.document(workspace / "Cargo.toml").get("workspace", {}).get("package", {})
        field = lambda key: inherited.get(key) if own.get(key) == {"workspace": True} else own.get(key)
        for key in ("name", "version", "license", "description", "publish"):
            expected = [] if key == "publish" and field(key) is False else field(key)
            if expected != data.get(key):
                self.issue("metadata_manifest_mismatch", name, field=key)
        if not data.get("version") or not data.get("description"):
            self.issue("metadata_missing", name)
        if data.get("publish") is not None and "crates-io" not in data["publish"]:
            self.issue("publish_disabled", name)
        if data.get("license") != "MIT OR Apache-2.0" or data.get("license_file"):
            self.issue("license_not_reviewed", name, spdx=data.get("license"), license_file=data.get("license_file"))
        licenses = []
        for leaf in ("LICENSE-MIT", "LICENSE-APACHE"):
            file = directory / leaf
            if not file.is_file() or not self.read(file).strip():
                self.issue("physical_license_missing", name, path=str(file.relative_to(self.root)))
            else:
                licenses.append({"path": str(file.relative_to(self.root)), "sha256": self.checked[file]})
        patterns = {key: field(key) for key in ("include", "exclude")}
        for key, values in patterns.items():
            if values is None:
                continue
            if not isinstance(values, list) or not all(isinstance(p, str) for p in values):
                raise ValueError("未解析的 package." + key)
            for pattern in values:
                if ".." in PurePosixPath(pattern.replace("\\", "/").lstrip("!/")).parts or ":" in pattern:
                    self.issue("package_pattern_escape", name, field=key, pattern=pattern)
        for target in data["targets"]:
            entry = self.path(target["src_path"])
            if not entry.is_relative_to(directory):
                self.issue("target_outside_package", name, path=str(entry.relative_to(self.root)))
            self.read(entry)
        record = {"name": name, "version": data["version"], "manifest": str(path.relative_to(self.root)),
                  "manifest_sha256": self.checked[path], "license": data.get("license"), "licenses": licenses,
                  **patterns, "package_files": "not_verified", "dependencies": []}
        self.report["packages"].append(record)
        return record

    def dependencies(self, record, data, by_directory, edges):
        for dependency in data["dependencies"]:
            kind = dependency.get("kind")
            if kind not in (None, "normal", "build", "dev"):
                raise ValueError("尚未支持的 Cargo 依赖类型：" + str(kind))
            dev = kind == "dev"
            item = {key: dependency.get(key) for key in ("name", "rename", "req", "kind", "optional", "target", "source", "registry")}
            req = dependency.get("req")
            if not req or req == "*":
                self.issue("dependency_version_missing_or_wildcard", record["name"], warning=dev, dependency=item)
            if dependency.get("registry") not in (None, "https://github.com/rust-lang/crates.io-index", "https://index.crates.io/"):
                self.issue("foreign_registry", record["name"], warning=dev, dependency=item)
            if str(dependency.get("source", "")).startswith("git+"):
                self.issue("git_registry_fallback_unverified", record["name"], warning=True, dependency=item)
            if dependency.get("path"):
                target = self.path(dependency["path"])
                item["path"] = str(target.relative_to(self.root))
                local = by_directory.get(target)
                if local is None or local["name"] != dependency["name"]:
                    self.issue("local_dependency_missing_or_wrong_name", record["name"], warning=dev, dependency=item)
                elif not dev:
                    edges[record["name"]].add(local["name"])
                    item["local_version"] = local["version"]
            record["dependencies"].append(item)

    def resources(self, directories):
        def owner(path):
            directory = next((d for d in sorted(self.package_roots, key=lambda p: len(p.parts), reverse=True) if path.is_relative_to(d)), None)
            return directory if directory in directories else None
        records = self.sources.get("resources")
        if not isinstance(records, list):
            raise ValueError("缺少权威导出资源扫描记录")
        self.report["resources"] = []
        for resource in records:
            origins = self.origins.get(resource["source"], [])
            for source in origins:
                directory = owner(source)
                if directory is None:
                    continue
                self.read(source)
                kind = resource.get("kind", "manifest-" + resource.get("field", "unknown"))
                entry = {"source": str(source.relative_to(self.root)), "kind": kind}
                targets = self.origins.get(resource.get("target"), []) if resource.get("target") else []
                if kind == "file" or "field" in resource:
                    if not targets:
                        self.issue("include_resource_missing", directories[directory]["name"], resource=resource)
                    for target in targets:
                        self.read(target)
                        if owner(target) != directory:
                            self.issue("include_cross_package", directories[directory]["name"], warning=resource.get("field") in ("readme", "license-file"), source=entry["source"], target=str(target.relative_to(self.root)))
                else:
                    self.issue("resource_expansion_not_verified", directories[directory]["name"], warning=True, resource=resource)
                entry["targets"] = [str(p.relative_to(self.root)) for p in targets]
                self.report["resources"].append(entry)


def audit(root: Path, metadata, sources: dict, expected_count=29) -> dict:
    """检查独立 RCMG 根；metadata 可为一份或多份官方 format-version=1 JSON。

    合并 vendor 单独 workspace 时使用列表。所有 normal/build 声明均计入发布拓扑，
    不按当前激活 feature/cfg 裁剪；dev 只记录。通过也不代表打包、法律或发布验收。
    """
    check = None
    try:
        check = _Audit(Path(root), sources)
        check.report["input_hashes"] = {key: _digest(json.dumps(value, sort_keys=True, ensure_ascii=False).encode("utf-8"))
                                         for key, value in (("metadata_canonical_sha256", metadata), ("sources_canonical_sha256", sources))}
        if sources.get("repository") != "rcmg" or sources.get("distribution") != "crates-io":
            check.issue("not_rcmg_registry_export")
        if sources.get("errors") or sources.get("consumer_patches"):
            check.issue("export_has_unresolved_errors_or_patches")
        candidates, data = check.candidates(), {}
        if len(candidates) != expected_count:
            check.issue("package_count_mismatch", expected=expected_count, actual=len(candidates))
        for document in metadata if isinstance(metadata, list) else [metadata]:
            if document["version"] != 1:
                raise ValueError("只支持官方 metadata format-version=1")
            workspace = check.path(document["workspace_root"])
            for package in document["packages"]:
                if package.get("source") is not None:
                    continue
                path = check.path(package["manifest_path"])
                if path in data and data[path][0] != package:
                    raise ValueError("合并的 metadata 对同一包内容不一致")
                data[path] = package, workspace
        edges, directories = {}, {}
        for path, document in candidates.values():
            if path not in data:
                check.issue("cargo_metadata_package_missing", document["package"]["name"])
                continue
            package, workspace = data[path]
            record = check.package(path, document, package, workspace)
            directories[path.parent] = record
            edges[record["name"]] = set()
        for path, (package, _) in data.items():
            if path.parent in directories:
                check.dependencies(directories[path.parent], package, directories, edges)
        check.resources(directories)
        sorter = TopologicalSorter(edges)
        try:
            sorter.prepare()
            while sorter.is_active():
                layer = sorted(sorter.get_ready())
                check.report["publish_layers"].append(layer)
                sorter.done(*layer)
            check.report["publish_order"] = [p for layer in check.report["publish_layers"] for p in layer]
        except CycleError as error:
            check.issue("publish_dependency_cycle", cycle=list(error.args[1]))
        for path, digest in check.checked.copy().items():
            if _digest(path.read_bytes()) != digest:
                raise ValueError("审计期间输入变化：" + str(path))
        check.report["inspected_sources"] = [{"path": str(p.relative_to(check.root)), "sha256": digest} for p, digest in sorted(check.checked.items())]
        check.report["static_ready"] = not check.report["blockers"]
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        if check is None:
            return {"static_ready": False, "ready": False, "blockers": [{"code": "invalid_input", "message": str(error)}]}
        check.issue("invalid_input", message=str(error))
    return check.report


def main(argv=None):
    # 独立CLI向管道输出UTF-8 JSON，不随Windows控制台代码页改变中文错误编码。
    import sys
    sys.stdout.reconfigure(encoding="utf-8")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path.cwd())
    parser.add_argument("--metadata", type=Path, action="append", required=True)
    parser.add_argument("--sources", type=Path)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args(argv)
    metadata = [json.loads(path.read_text(encoding="utf-8-sig")) for path in args.metadata]
    sources = json.loads((args.sources or args.root / "SOURCES.json").read_text(encoding="utf-8-sig"))
    report = audit(args.root, metadata, sources)
    print(json.dumps(report, ensure_ascii=False, indent=2))
    return 2 if args.check and not report["static_ready"] else 0


if __name__ == "__main__":
    raise SystemExit(main())
