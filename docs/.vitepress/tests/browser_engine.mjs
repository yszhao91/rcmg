// 验收工具的真实浏览器选择；不改变文档站或算法实现。
import assert from 'node:assert/strict';
import {resolve} from 'node:path';

export async function launchEngine(playwright,args){
 const engine=args.engine||'chromium';
 assert.ok(['chromium','firefox'].includes(engine),'Unsupported verification browser engine');
 const browser=await playwright[engine].launch({headless:true,
  ...(args.browser?{executablePath:resolve(args.browser)}:{}),
  ...(args.proxy?{proxy:{server:args.proxy}}:{}),
  ...(engine==='firefox'?{firefoxUserPrefs:{'dom.events.testing.asyncClipboard':true}}:{})});
 return {browser,engine};
}
