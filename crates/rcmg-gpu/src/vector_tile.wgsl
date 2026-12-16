// 宿主声明 var<storage,read> clip_words:array<u32>。uv 左下闭、右上开。
// page 为宿主已校验的页首 u32 下标。表中所有偏移均相对于该页。
fn vector_tile_covers_at(page:u32, uv:vec2<f32>)->bool {
    if !all(uv >= vec2<f32>(0.0)) || !all(uv < vec2<f32>(1.0)) { return false; }
    let n = clip_words[page];
    let cell = vec2<u32>(uv*f32(n));
    let header = page+4u+3u*(cell.y*n+cell.x);
    let start = page+clip_words[header];
    let len = clip_words[header+1u];
    var inside = clip_words[header+2u]!=0u;
    for (var i=0u; i<len; i++) {
        let k = start+4u*i;
        let a = bitcast<vec2<f32>>(vec2<u32>(clip_words[k],clip_words[k+1u]));
        let b = bitcast<vec2<f32>>(vec2<u32>(clip_words[k+2u],clip_words[k+3u]));
        if a.y<=uv.y && uv.y<b.y && (uv.x-a.x)*(b.y-a.y)<(b.x-a.x)*(uv.y-a.y) {
            inside = !inside;
        }
    }
    return inside;
}

fn vector_tile_covers(uv:vec2<f32>)->bool {
    return vector_tile_covers_at(0u, uv);
}
