// 正文从原 Markdown 投影；generated 只作构建缓存，不能成为第二份权威文档。
import { readFile, mkdir, writeFile } from 'node:fs/promises';
import { resolve, dirname, relative } from 'node:path';
import {examplePath,scenarios,scenarioTitle,validateRoutes} from './example_routes.mjs';

export async function prepareContent(paths) {
  const pages = [
    ['README.md', 'index.md'],
    ['README.en.md', 'en/index.md'],
    ['docs/WEB_AND_RUST_USAGE.md', 'guide.md'],
    ['docs/modules/README.md', 'modules.md'],
    ['docs/START_HERE.md', 'start.md'],
    ['docs/EXAMPLE_DIRECTORY.md', 'examples.md'],
    ['docs/architecture/mainstream-audit.md', 'capabilities.md'],
    ['docs/releases/0.4.0.md', 'releases/0.4.0.md'],
    ['docs/releases/0.3.0.md', 'releases/0.3.0.md'],
    ['docs/releases/0.2.0.md', 'releases/0.2.0.md'],
    ['docs/releases/0.2.0-performance.md', 'releases/0.2.0-performance.md'],
  ];
  const catalog = JSON.parse(await readFile(resolve(paths.docs, 'examples/catalog.json'), 'utf8'));
  const exampleRoutes = validateRoutes(catalog);
  for (const module of catalog.capability_groups) pages.push([module.module_doc, `reference/${module.id}.md`]);
  const names = new Map(pages.map(([source, output]) => [resolve(paths.library, source), `/${output.replace(/\.md$/, '')}`]));
  names.set(resolve(paths.library, 'docs/examples/catalog.json'), '/catalog');
  names.set(resolve(paths.library, 'docs/examples/README.md'), '/catalog');
  const demoReadme = resolve(paths.demo, 'README.md');
  names.set(demoReadme, '/web-guide');
  const sources = pages.map(([source, output]) => [resolve(paths.library, source), output]);
  sources.push([demoReadme, 'web-guide.md']);
  // 源码展示只读取同一 catalog 指定的实际原文件；生成物不是另一份手工示例。
  const examples = {};
  for (const entry of catalog.examples) {
    const root = entry.source.root === 'rcmg' ? paths.library : resolve(paths.demo, '../..');
    const source = resolve(root, entry.source.path);
    const local = relative(root, source);
    if (local.startsWith('..') || source === root) throw new Error(`示例源码越界：${entry.id}`);
    const code = await readFile(source, 'utf8');
    examples[entry.id] = { code, language: source.endsWith('.rs') ? 'rust' : 'js',
      url: 'https://github.com/yszhao91/rcmg/blob/HEAD/' + (entry.exported_source || entry.source.path) };
  }
  await mkdir(paths.generated, { recursive: true });
  await writeFile(resolve(paths.generated, 'example_sources.json'), JSON.stringify(examples), 'utf8');
  const hashes = [];
  for (const [source, output] of sources) {
    let body = await readFile(source, 'utf8');
    body = body.replace(/(\]\()([^\s)]+)\)/g, (all, start, href) => {
      // 仓库正文使用公开示例地址，离线预览与子路径部署使用本站同一条已登记路由。
      const site = 'https://yszhao91.github.io/rcmg';
      if (href.startsWith(site + '/examples/') && exampleRoutes.has(href.slice(site.length))) {
        return start + href.slice(site.length) + ')';
      }
      if (href.startsWith('#') || /^[a-z]+:/i.test(href) || href.startsWith('/')) return all;
      const [path, fragment] = href.split('#');
      const absolute = resolve(dirname(source), path);
      // 仓库 README 和文档主页共用原生案例截图。交给 Vite 生成带摘要的发布地址。
      if (/^docs\/gallery\/[a-z0-9-]+\.png$/.test(path)) {
        const parent=dirname(resolve(paths.generated,output));
        return start+relative(parent,absolute).replaceAll('\\','/')+')';
      }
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
    ['labs.md', '---\noutline: false\nsidebar: true\naside: false\npageClass: rcmg-labs-page\n---\n# 算法示例 / Algorithm examples\n\n每个示例独立打开。单项算法、综合流程与源码分开查找。[完整目录](./examples)\n\n<ExampleLanding />\n'],
    ['workflows.md', '---\noutline: false\nsidebar: true\naside: false\n---\n# 综合流程 / Workflows\n\n组合使用多项能力的应用示例；单项能力见[算法示例](./examples)。\n\n<ExampleDirectory initial-mode="workflow" />\n'],
  ]) await writeFile(resolve(paths.generated, name), content, 'utf8');
  for(const entry of catalog.examples){
    for(const scenario of [undefined,...scenarios(entry)]){
      const path=examplePath(entry,scenario).slice(1).replace(/\.html$/,'.md');
      const target=resolve(paths.generated,path);await mkdir(dirname(target),{recursive:true});
      const title=scenarioTitle(entry,scenario);
      await writeFile(target,`---\ntitle: ${JSON.stringify(title)}\noutline: false\nsidebar: true\naside: false\npageClass: rcmg-labs-page\n---\n\n<ExamplePage entry-id=${JSON.stringify(entry.id)}${scenario?' scenario-id='+JSON.stringify(scenario.id):''} />\n`,'utf8');
    }
  }
  return hashes;
}
