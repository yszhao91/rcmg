"""npm真打包、逐字节核对、离线tgz消费及TS验证；不编译Rust、不发布、不下载依赖。"""
import argparse
import hashlib
import json
import shutil
import subprocess
import tarfile
from datetime import datetime, timezone
from pathlib import Path


def sha(data):
    return hashlib.sha256(data).hexdigest()


def now():
    return datetime.now(timezone.utc).isoformat()


def verify(package: Path, output: Path, typescript: Path):
    package, output, typescript = package.resolve(), output.resolve(), typescript.resolve()
    if output.exists():
        raise ValueError("验收输出必须为新目录，禁止覆盖原始失败/成功证据")
    if not typescript.is_file():
        raise ValueError("需要已有TypeScript的lib/tsc.js；验收器不会自动安装")
    node = shutil.which("node")
    npm = shutil.which("npm.cmd") or shutil.which("npm")
    if not node or not npm:
        raise ValueError("需要现有node/npm")
    output.mkdir(parents=True)
    report = {"status": "running", "started_utc": now(), "package": str(package), "commands": [],
              "limitations": ["仅本机Node与显式字节初始化Web模块；HTTP/浏览器、Bundler资源复制需另验。",
                              "类型验证不等于所有浏览器支持；不是公开发布或scope权限验证。"]}

    def command(name, arguments, cwd):
        result = subprocess.run([str(value) for value in arguments], cwd=cwd, capture_output=True,
                                encoding="utf-8", errors="replace", timeout=60, check=False)
        (output / f"{name}.stdout.log").write_text(result.stdout, encoding="utf-8")
        (output / f"{name}.stderr.log").write_text(result.stderr, encoding="utf-8")
        report["commands"].append({"name": name, "argv": [str(value) for value in arguments],
                                   "cwd": str(cwd), "exit_code": result.returncode})
        if result.returncode:
            raise RuntimeError(f"{name}失败，见原始日志")
        return result.stdout

    try:
        manifest = json.loads((package / "package.json").read_text(encoding="utf-8"))
        provenance = json.loads((package / "PROVENANCE.json").read_text(encoding="utf-8"))
        if manifest.get("scripts") or manifest.get("dependencies"):
            raise ValueError("当前零依赖候选不允许附带安装脚本或额外依赖")
        report["node_version"] = command("node-version", [node, "--version"], output).strip()
        report["npm_version"] = command("npm-version", [npm, "--version"], output).strip()
        report["typescript_version"] = command("typescript-version", [node, typescript, "--version"], output).strip()
        packed = json.loads(command("npm-pack", [npm, "pack", "--json", "--ignore-scripts", "--offline",
                           "--pack-destination", output], package))
        if len(packed) != 1 or Path(packed[0]["filename"]).name != packed[0]["filename"]:
            raise ValueError("npm pack返回非法产物名")
        tarball = output / packed[0]["filename"]
        expected = {item["path"]: item["sha256"] for item in provenance["files"]}
        expected["PROVENANCE.json"] = sha((package / "PROVENANCE.json").read_bytes())
        actual = {}
        with tarfile.open(tarball, "r:gz") as archive:
            for member in archive.getmembers():
                if member.isdir():
                    continue
                if not member.isfile() or not member.name.startswith("package/"):
                    raise ValueError(f"压缩包非法文件：{member.name}")
                path = member.name[len("package/"):]
                if path in actual:
                    raise ValueError(f"压缩包重复文件：{path}")
                actual[path] = sha(archive.extractfile(member).read())
        if actual != expected:
            raise ValueError(f"npm pack内容与声明不一致：{sorted(set(actual) ^ set(expected))}")
        report["tarball"] = {"path": str(tarball), "bytes": tarball.stat().st_size,
                              "sha256": sha(tarball.read_bytes()), "files": actual,
                              "npm_integrity": packed[0]["integrity"]}
        consumer = output / "consumer"
        consumer.mkdir()
        (consumer / "package.json").write_text('{"name":"rcmg-offline-consumer","private":true,"type":"module"}\n', encoding="utf-8")
        command("npm-install-offline", [npm, "install", "--offline", "--ignore-scripts", "--no-audit",
                 "--no-fund", "--package-lock=false", "--registry=http://127.0.0.1:9", tarball], consumer)
        # 消费代码只解析独立node_modules；不使用源码仓路径/别名或链接包。
        for filename in ("consumer.mjs", "consumer.mts", "consumer.cts", "browser.mts"):
            text = (Path(__file__).parent / filename).read_text(encoding="utf-8").replace("@API_NAMES@", json.dumps(provenance["api_coverage"]))
            if provenance.get("api_profile") in ("0.2", "0.3", "0.4") and filename.endswith((".mts",".cts")):
                text += (Path(__file__).parent/"release2_types.txt").read_text(encoding="utf-8")
                if provenance["api_profile"] in ("0.3", "0.4"):
                    text += (Path(__file__).parent/"release3_types.txt").read_text(encoding="utf-8")
                    if filename!="browser.mts":text+='\ncheckSketchSurface();\n'
                if filename!="browser.mts":text+='\ncheckExpandedSurface();\n'
            text=text.replace("@PACKAGE@", manifest["name"])
            (consumer / filename).write_text(text, encoding="utf-8")
        (consumer/"release2_checks.mjs").write_text((Path(__file__).parent/"release2_checks.mjs").read_text(encoding="utf-8"),encoding="utf-8")
        report["javascript"] = json.loads(command("javascript-consumer", [node, "consumer.mjs"], consumer))
        installed = consumer / "node_modules" / manifest["name"]
        if Path(report["javascript"]["package_json"]).resolve() != (installed / "package.json").resolve():
            raise ValueError("消费者没有使用离线安装包")
        common = [node, typescript, "--strict", "--target", "ES2022", "--lib", "ES2022,DOM", "--skipLibCheck", "false"]
        command("typescript-node", [*common, "--module", "NodeNext", "--moduleResolution", "NodeNext",
                                   "--outDir", "compiled", "consumer.mts", "consumer.cts"], consumer)
        command("typescript-browser", [*common, "--module", "ESNext", "--moduleResolution", "Bundler",
                                      "--noEmit", "browser.mts"], consumer)
        # 编译结果复制到独立文件名，不覆盖原JS验收脚本。
        report["typescript_esm"] = json.loads(command("typescript-esm-runtime", [node, "compiled/consumer.mjs"], consumer))
        report["typescript_cjs"] = json.loads(command("typescript-cjs-runtime", [node, "compiled/consumer.cjs"], consumer))
        report["expanded_types_and_runtime_checked"] = provenance.get("api_profile") in ("0.2", "0.3", "0.4")
        report["build_provenance"] = provenance
        report["status"] = "passed"
    except Exception as error:
        report["status"] = "failed"
        report["error"] = str(error)
    finally:
        report["finished_utc"] = now()
        (output / "npm-consumer-report.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--package", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--typescript", type=Path, required=True)
    args = parser.parse_args()
    result = verify(args.package, args.output, args.typescript)
    print(json.dumps({"status": result["status"], "error": result.get("error"), "output": str(args.output)}, ensure_ascii=False))
    raise SystemExit(result["status"] != "passed")
