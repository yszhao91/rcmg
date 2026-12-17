import { execFileSync } from 'node:child_process';
import { resolve } from 'node:path';
import { defineConfig } from 'vitepress';
import { layoutPaths } from './paths.mjs';
import { prepareContent } from './content.mjs';
import { readFile } from 'node:fs/promises';
const catalog = JSON.parse(await readFile(new URL('../examples/catalog.json', import.meta.url), 'utf8'));
const labels = {foundation:'基础与数据结构', geometry:'几何、曲线与网格', algorithms:'空间、拓扑与解算', numerics:'数值计算', domains:'领域计算', platform:'平台与绑定', spatial:'空间索引'};
const references = Object.entries(labels).map(([category,text]) => ({text,collapsed:true,items:catalog.capability_groups
  .filter(module => module.category === category).map(module => ({text:module.id,link:`/reference/${module.id}`}))})).filter(group=>group.items.length);

const paths = await layoutPaths(process.env.RCMG_DOCS_LAYOUT || 'standalone');
await prepareContent(paths);
// 文档使用自身字母标识，避免浏览器向域名根请求不存在的 favicon.ico。
const favicon = 'data:image/svg+xml,' + encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" rx="6" fill="#263d63"/><text x="16" y="24" text-anchor="middle" font-family="sans-serif" font-size="24" font-weight="700" fill="white">R</text></svg>');

export default defineConfig({
  lang: 'zh-CN', title: 'RCMG', description: 'Rust Common Math & Geometry · Rust 通用数学、几何与数据结构',
  base: paths.base, srcDir: './.vitepress/generated', publicDir: false,
  // 四视口使用独立静态页，在线和离线模式共用同一组相机、控件和着色。
  buildEnd({outDir}) {
    execFileSync(process.execPath,[resolve(paths.library,'examples/showcase/sweep-comparison/bundle.mjs'),
      '--online',resolve(outDir,'demos/sweep-comparison/index.html')],{stdio:'inherit'});
  },
  cleanUrls: false, lastUpdated: false,
  head: [['link', { rel: 'icon', type: 'image/svg+xml', href: favicon }]],
  vite: { resolve: { alias: { '@rcmg-demo': paths.demo } } },
  themeConfig: {
    sidebarMenuLabel: '示例与文档 / Menu',
    search: { provider: 'local' },
    nav: [
      { text: '文档导航', link: '/start' }, { text: '入门', link: '/' }, { text: '模块', link: '/modules' },
      { text: '单项算法', link: '/examples' }, { text: '综合流程', link: '/workflows' },
      { text: '能力与缺口', link: '/capabilities' },
      { text: 'Rust API', link: '/api/rcmg/index.html', target: '_self' },
    ],
    sidebar: [
      { text: '使用 RCMG', items: [
        { text: '阅读路线', link: '/start' }, { text: '概览与接入', link: '/' }, { text: 'Rust / Web 边界', link: '/guide' },
        { text: '模块与算法分类', link: '/modules' }, { text: 'WASM 调用合同', link: '/web-guide' },
        { text: '能力、缺口与接口设计', link: '/capabilities' },
        { text: '0.4.0 · Release 3 与 4', link: '/releases/0.4.0' },
        { text: '0.3.0 候选与验收合同', link: '/releases/0.3.0' },
        { text: '0.2.0 交付范围', link: '/releases/0.2.0' },
        { text: '性能与未达目标', link: '/releases/0.2.0-performance' },
      ] },
      { text: '验证与实践', items: [
        { text: '按能力查找示例', link: '/examples' }, { text: '验证记录', link: '/catalog' }, { text: '交互式算法实验', link: '/labs' },
      ] },
      { text: '模块参考 / Module reference', items: references },
    ],
    socialLinks: [{ icon: 'github', link: 'https://github.com/yszhao91/rcmg' }],
    outline: { label: '本页内容', level: [2, 3] },
    docFooter: { prev: '上一页', next: '下一页' },
    footer: { message: '正文与状态读取原文档及 catalog.json；示例不代表全库能力认证。' },
  },
  locales: {
    root: { label: '简体中文', lang: 'zh-CN', themeConfig: { langMenuLabel: '语言 / Language' } },
    en: { label: 'English', lang: 'en', link: '/en/', title: 'RCMG',
      description: 'Rust Common Math & Geometry: reusable data structures, mathematics and computational geometry',
      themeConfig: {
        nav: [{ text: 'Getting started', link: '/en/' }, { text: 'Examples · 双语', link: '/labs' },
          { text: 'Verification catalog · 原始记录', link: '/catalog' }, { text: 'Rust API', link: '/api/rcmg/index.html', target: '_self' }],
        sidebar: [{ text: 'English introduction / Shared references', items: [
          { text: 'Documentation map · 双语', link: '/start' }, { text: 'Example directory · 双语', link: '/examples' }, { text: 'Overview and integration', link: '/en/' }, { text: 'Example explorer · bilingual', link: '/labs' },
          { text: 'Modules · original Chinese reference', link: '/modules' },
          { text: 'WASM contract · original Chinese reference', link: '/web-guide' },
          { text: '0.4.0 · Releases 3 and 4', link: '/releases/0.4.0' },
          { text: '0.3.0 candidate · Chinese reference', link: '/releases/0.3.0' },
          { text: '0.2.0 scope · Chinese reference', link: '/releases/0.2.0' },
          { text: 'Performance and limits · 原始记录', link: '/releases/0.2.0-performance' },
        ] }],
        outline: { label: 'On this page', level: [2, 3] }, langMenuLabel: 'Language',
        docFooter: { prev: 'Previous', next: 'Next' },
        footer: { message: 'The English introduction shares the original API, catalog and bilingual examples. Not all reference documents are translated.' },
      } },
  },
});
