// 正文从原 Markdown 投影；generated 只作构建缓存，不能成为第二份权威文档。
import { readFile, mkdir, writeFile } from 'node:fs/promises';
import { resolve, dirname, relative } from 'node:path';

export async function prepareContent(paths) {
  const pages = [
    ['README.md', 'index.md'],
    ['docs/WEB_AND_RUST_USAGE.md', 'guide.md'],
    ['docs/modules/README.md', 'modules.md'],
  ];
  const names = new Map(pages.map(([source, output]) => [resolve(paths.library, source), `/${output.replace(/\.md$/, '')}`]));
  names.set(resolve(paths.library, 'docs/examples/catalog.json'), '/catalog');
  names.set(resolve(paths.library, 'docs/examples/README.md'), '/catalog');
  const demoReadme = resolve(paths.demo, 'README.md');
  names.set(demoReadme, '/web-guide');
  const sources = pages.map(([source, output]) => [resolve(paths.library, source), output]);
  sources.push([demoReadme, 'web-guide.md']);
  const hashes = [];
  for (const [source, output] of sources) {
    let body = await readFile(source, 'utf8');
    body = body.replace(/(\]\()([^\s)]+)\)/g, (all, start, href) => {
      if (href.startsWith('#') || /^[a-z]+:/i.test(href) || href.startsWith('/')) return all;
      const [path, fragment] = href.split('#');
      const absolute = resolve(dirname(source), path);
      const local = names.get(absolute);
      let target = local;
      if (!target) {
        let exported = relative(paths.library, absolute).replaceAll('\\', '/');
        if (exported.startsWith('../examples/oss-rcmg-')) exported = exported.slice(3);
        if (exported.startsWith('../')) throw new Error(`正文链接越出独立发布范围：${source} → ${href}`);
        target = 'https://github.com/yszhao91/rcmg/blob/HEAD/' + exported;
      }
      return start + target + (fragment ? '#' + fragment : '') + ')';
    });
    const target = resolve(paths.generated, output);
    await mkdir(dirname(target), { recursive: true });
    await writeFile(target, '<!-- 生成自原 Markdown，禁止在此编辑。 -->\n' + body, 'utf8');
    hashes.push({ source, output });
  }
  for (const [name, content] of [
    ['catalog.md', '# 示例与验证目录\n\n<ExampleCatalog />\n'],
    ['labs.md', '---\noutline: false\n---\n# WASM 算法实验\n\n输入、计算和图形共用原 Rust/WASM 结果。运行错误与预算限制保留，修改输入可重试。\n\n<AlgorithmLabs />\n'],
  ]) await writeFile(resolve(paths.generated, name), content, 'utf8');
  return hashes;
}
