// 显示投影仅消费Rust回执；不生成噪声、归一化或改写原样本。
export function r8Receipt(summary) {
  if (!summary || !Object.hasOwn(summary,'r8_row_major')) return null;
  const {width,height,r8_row_major:pixels}=summary;
  if (!Number.isSafeInteger(width) || width<1 || !Number.isSafeInteger(height) || height<1 ||
      !Number.isSafeInteger(width*height) || !Array.isArray(pixels) || pixels.length!==width*height ||
      pixels.some(value=>!Number.isInteger(value)||value<0||value>255)) {
    throw new Error('R8回执的像素尺寸、布局或灰度值无效 / Invalid native R8 receipt');
  }
  return {width,height,pixels};
}

export function writeR8(raster,rgba) {
  if (rgba.length!==raster.pixels.length*4) throw new Error('RGBA显示缓冲尺寸不匹配');
  for(let i=0;i<raster.pixels.length;i++) {
    rgba[i*4]=rgba[i*4+1]=rgba[i*4+2]=raster.pixels[i]; rgba[i*4+3]=255;
  }
}
