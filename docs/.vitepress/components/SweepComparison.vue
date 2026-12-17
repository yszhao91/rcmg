<script setup>
import {onBeforeUnmount,onMounted,ref} from 'vue';
import {withBase} from 'vitepress';

const demo=withBase('/demos/sweep-comparison/');
const viewer=ref(null);
let observer;
// 同站演示与独立窗口共用一个入口。让正文跟随控制栏换行和四个视口的实际高度。
function fit(){
  observer?.disconnect();
  const frame=viewer.value;
  const body=frame.contentDocument?.body;
  if(!body?.querySelector('#board'))return;
  observer=new ResizeObserver(()=>{
    frame.style.height=Math.ceil(body.getBoundingClientRect().height)+'px';
  });
  observer.observe(body);
}
onMounted(fit);
onBeforeUnmount(()=>observer?.disconnect());
</script>

<template>
 <div class="sweep-tools">
  <span>半径从 5 m 调到 4 m，观察 Fillet 和 Mixed 的切点。</span>
  <a :href="demo" target="_blank" rel="noopener">全屏打开 ↗</a>
 </div>
 <iframe ref="viewer" class="sweep-view" title="双孔管廊转角对照" :src="demo" @load="fit" />
 <p class="sweep-guide">Round 保留原折点，外侧半径取决于截面偏距。Fillet 沿相切圆弧转动整个截面。Mixed 仅在第二个弯道使用 Fillet。Miter 将两侧壁延伸到交线。</p>
 <p class="sweep-guide">关闭「空间 B-Rep」可切换到<a :href="withBase('/examples/showcase-cad-sweep.html')">平面接头</a>，对比 Square、Bevel 和尖角超限时的方切。体积由显示网格估算。</p>
</template>

<style scoped>
.sweep-tools{display:flex;flex-wrap:wrap;gap:4px 16px;justify-content:space-between;margin-bottom:12px;font-size:14px}
.sweep-tools a{white-space:nowrap}
.sweep-view{display:block;width:100%;height:680px;border:0;outline:1px solid var(--vp-c-divider)}
.sweep-guide{margin:12px 0;font-size:14px;line-height:1.7}
</style>
