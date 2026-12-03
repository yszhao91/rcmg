// 只提供本示例及明确目录文件；不公开父目录，也不自动猜测仓库布局。
import { createServer } from "node:http";
import { readFile, realpath, stat } from "node:fs/promises";
import { dirname, extname, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
const root = dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const layout = args.length === 0 ? "standalone" : args.length === 2 && args[0] === "--layout" ? args[1] : "";
if (!["standalone", "xor"].includes(layout)) throw new Error("用法：node serve.mjs [--layout standalone|xor]");
const repository = resolve(root, "../..");
const catalogRelative = layout === "xor" ? "rcmg/docs/examples/catalog.json" : "docs/examples/catalog.json";
const catalog = resolve(repository, catalogRelative);
const html = await readFile(resolve(root, "catalog.html"), "utf8");
if (!html.includes(`name="rcmg-catalog" content="../../${catalogRelative}"`)) {
  throw new Error(`目录页面与 ${layout} 布局不匹配；Xor 源树须传 --layout xor，独立仓库须使用正式导出页面`);
}
if (layout === "standalone") {
  const provenance = JSON.parse(await readFile(resolve(repository, "SOURCES.json"), "utf8"));
  if (provenance.repository !== "rcmg") throw new Error("独立布局缺少 RCMG 导出来源合同");
} else {
  for (const relative of ["rcmg/Cargo.toml", "rcmg/tools/examples_catalog.py"]) {
    if (!(await stat(resolve(repository, relative))).isFile()) throw new Error("Xor 布局缺少原库入口");
  }
}
const catalogData = JSON.parse(await readFile(catalog, "utf8"));
if (catalogData.schema_version !== 1 || !Array.isArray(catalogData.examples)
    || !Array.isArray(catalogData.capability_groups)) throw new Error("示例目录结构不正确");
const catalogPath = await realpath(catalog);
if (catalogPath !== catalog) throw new Error("目录来源不能通过链接重定向");
const staticRoot = await realpath(root);
const types = { ".html": "text/html; charset=utf-8", ".mjs": "text/javascript", ".js": "text/javascript",
  ".wasm": "application/wasm", ".css": "text/css; charset=utf-8", ".json": "application/json; charset=utf-8" };
const server = createServer(async (request, response) => {
  try {
    if (!["GET", "HEAD"].includes(request.method)) { response.writeHead(405).end(); return; }
    const pathname = decodeURIComponent(new URL(request.url, "http://localhost").pathname);
    let file;
    if (pathname === "/" + catalogRelative) {
      file = catalog;
      if (await realpath(file) !== catalogPath) { response.writeHead(403).end(); return; }
    } else {
      file = await realpath(resolve(root, `.${pathname === "/" ? "/index.html" : pathname}`));
      if (!file.startsWith(staticRoot + sep)) { response.writeHead(403).end(); return; }
    }
    const content = await readFile(file);
    response.writeHead(200, { "Content-Type": types[extname(file)] ?? "application/octet-stream",
      "Cache-Control": "no-store", "X-Content-Type-Options": "nosniff" });
    response.end(request.method === "HEAD" ? undefined : content);
  } catch { response.writeHead(404).end(); }
});
server.listen(Number(process.env.PORT ?? 8080), "127.0.0.1", () => {
  console.log(`RCMG Web: http://127.0.0.1:${server.address().port}`);
});
