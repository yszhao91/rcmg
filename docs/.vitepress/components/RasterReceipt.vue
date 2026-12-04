<script setup>
import {ref,shallowRef,watch} from 'vue';
import {r8Receipt,writeR8} from './raster_receipt.mjs';
const props=defineProps({summary:Object});
const canvas=ref(), raster=shallowRef(null), failure=ref('');
watch(()=>props.summary,()=>{
  failure.value='';
  try { raster.value=r8Receipt(props.summary); }
  catch(error) { raster.value=null;failure.value=String(error); }
},{immediate:true});
watch([raster,canvas],()=>{
  if(!canvas.value || !raster.value)return;
  try {
    const {width,height}=raster.value;
    canvas.value.width=width;canvas.value.height=height;
    const context=canvas.value.getContext('2d');
    if(!context)throw new Error('二维纹理预览不可用 / 2D preview unavailable');
    const image=context.createImageData(width,height);
    writeR8(raster.value,image.data);context.putImageData(image,0,0);
  }catch(error){failure.value=String(error);}
},{flush:'post'});
</script>
<template>
  <figure v-if="raster || failure" data-r8-receipt :data-raster-state="failure?'error':'ready'">
    <figcaption>原生 R8 灰度纹理 / Native R8 texture
      <small v-if="raster">{{ raster.width }} × {{ raster.height }} px · 行优先 / row-major</small>
    </figcaption>
    <canvas v-if="raster" ref="canvas" role="img" aria-label="原生 R8 灰度纹理 / Native R8 texture" />
    <p v-if="failure" role="alert">{{ failure }}</p>
    <small>逐像素显示 Rust 返回值；下方曲面用于查看样本变化。 / Rust pixels; the surface below shows sample variation.</small>
  </figure>
</template>
<style scoped>
figure{margin:0;padding:12px;border-bottom:1px solid var(--vp-c-divider);}
figcaption{display:flex;flex-wrap:wrap;gap:8px;font-weight:600;font-size:13px;}
small{display:block;font-size:11px;font-weight:400;color:var(--vp-c-text-2);}
canvas{display:block;max-width:100%;width:256px;height:auto;image-rendering:pixelated;margin:10px 0;border:1px solid var(--vp-c-divider);}
</style>
