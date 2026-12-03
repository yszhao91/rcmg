// 仅按本框架 lockfile 的精确本地包读取声明，不扫描上层缓存或其它工程。
import { readFile, readdir, mkdir, copyFile, writeFile } from 'node:fs/promises';
import { resolve, dirname } from 'node:path';
import { regularFile } from './paths.mjs';

export async function npmNotices(docs, output) {
  const lock = JSON.parse(await readFile(resolve(docs, 'package-lock.json'), 'utf8'));
  const packages = [];
  for (const [relative, metadata] of Object.entries(lock.packages)) {
    if (!relative.startsWith('node_modules/')) continue;
    const directory = resolve(docs, relative);
    let entries;
    try { entries = await readdir(directory, { withFileTypes: true }); }
    catch (error) { if (error.code === 'ENOENT') continue; throw error; }
    const packagePath = await regularFile(docs, `${relative}/package.json`);
    const identity = JSON.parse(await readFile(packagePath, 'utf8'));
    const notices = entries.filter(entry => entry.isFile() && /^(LICENSE|LICENCE|NOTICE|COPYING|COPYRIGHT)/i.test(entry.name));
    const files = [];
    for (const notice of notices) {
      const source = await regularFile(docs, `${relative}/${notice.name}`);
      const target = `licenses/npm/${relative.slice('node_modules/'.length)}/${notice.name}`;
      await mkdir(dirname(resolve(output, target)), { recursive: true });
      await copyFile(source, resolve(output, target)); files.push(target);
    }
    packages.push({ name: identity.name, version: identity.version, license: identity.license || metadata.license,
      source: metadata.resolved, included_notices: files,
      notice_status: files.length ? 'original_files_copied' : 'no_package_root_notice_found',
      scope: '安装的构建依赖；不表示所有包代码都进入浏览器 bundle' });
  }
  const target = resolve(output, 'licenses/npm/packages.json');
  await mkdir(dirname(target), { recursive: true });
  await writeFile(target, JSON.stringify(packages, null, 2) + '\n', 'utf8');
  return packages;
}
