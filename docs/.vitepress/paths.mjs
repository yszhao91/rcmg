// 构建布局必须显式声明；不向上搜索其它仓库或借用私有资源。
import { fileURLToPath } from 'node:url';
import { dirname, resolve, relative, isAbsolute } from 'node:path';
import { readFile, realpath } from 'node:fs/promises';

export const here = dirname(fileURLToPath(import.meta.url));
export const library = resolve(here, '../..');
export const docs = resolve(library, 'docs');
export const generated = resolve(here, 'generated');
export const base = '/rcmg/';

export async function layoutPaths(layout) {
  if (!['standalone', 'xor'].includes(layout)) throw new Error('layout 必须为 standalone 或 xor');
  const demo = resolve(library, layout === 'xor' ? '../examples/oss-rcmg-web' : 'examples/oss-rcmg-web');
  if (layout === 'standalone') {
    const provenance = JSON.parse(await readFile(resolve(library, 'SOURCES.json'), 'utf8'));
    if (provenance.repository !== 'rcmg') throw new Error('独立构建必须使用正式 RCMG 导出');
  } else if ((await readFile(resolve(library, 'Cargo.toml'), 'utf8')).includes('xor-export')) {
    throw new Error('独立导出不能借用 Xor 父目录');
  }
  await readFile(resolve(demo, 'labs_cases.mjs'));
  return { library, docs, demo, generated, base };
}

export function inside(root, path) {
  const local = relative(root, resolve(path));
  return local !== '' && !local.startsWith('..') && !isAbsolute(local);
}

export async function regularFile(root, relativePath) {
  const file = resolve(root, relativePath);
  if (!inside(root, file) || await realpath(file) !== file) throw new Error(`资源越界或经链接重定向：${relativePath}`);
  return file;
}
