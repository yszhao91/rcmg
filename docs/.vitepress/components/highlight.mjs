// 复用 VitePress 已锁定的 Shiki；精确加载四种语言和两套主题，不携带全语言包。
import { createHighlighterCore } from 'shiki/core';
import { createOnigurumaEngine } from 'shiki/engine/oniguruma';
import onigUrl from 'shiki/onig.wasm?url';
import light from 'shiki/themes/github-light.mjs';
import dark from 'shiki/themes/github-dark.mjs';

const languages = { ts: () => import('shiki/langs/typescript.mjs'), js: () => import('shiki/langs/javascript.mjs'),
  rust: () => import('shiki/langs/rust.mjs'), json: () => import('shiki/langs/json.mjs') };
const highlighter = createHighlighterCore({ langs: [], themes: [light, dark],
  engine: createOnigurumaEngine(fetch(onigUrl)) });

export async function highlight(code, language) {
  const instance = await highlighter;
  if (!languages[language]) throw new Error(`不支持的展示语言 / Unsupported language: ${language}`);
  await instance.loadLanguage((await languages[language]()).default);
  return instance.codeToHtml(code, { lang: language, themes: { light: 'github-light', dark: 'github-dark' } });
}
