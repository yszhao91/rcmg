// 导航只读取原目录，入口必须唯一归类；交叉能力仍由模块/结构索引查询。
export function exampleDirectory(catalog, entries = catalog.examples) {
  const groups = catalog.navigation_groups;
  if (!groups?.length) throw new Error('Missing example navigation');
  const known = new Set(groups.map(group => group.id));
  for (const entry of catalog.examples) {
    if (!known.has(entry.navigation_group)) throw new Error(`Unclassified example: ${entry.id}`);
  }
  return groups.map(group => ({ ...group, entries: entries.filter(entry => entry.navigation_group === group.id) }))
    .filter(group => group.entries.length);
}
