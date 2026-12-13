import test from 'node:test';
import assert from 'node:assert/strict';
import {inputControls} from '../components/lab_controls.mjs';
import {resultFacts,labGuide} from '../components/lab_guides.mjs';
test('PCA坡度有原合法范围和滑块；摘要不把未定方向当作统一朝向',()=>{
 const controls=inputControls({id:'pointcloud-normal'},{slope_x:0,slope_y:0});
 assert.deepEqual(controls.map(c=>[c.key,c.min,c.max]),[['slope_x',-4,4],['slope_y',-4,4]]);
 assert.match(labGuide({id:'pointcloud-normal'}).experiment,/五个共面/);
 const facts=resultFacts({normal:[0,0,1],sign:'undetermined'});assert.equal(facts[0].value,'0, 0, 1');assert.match(facts[1].value,/Sign undetermined/);
 assert.deepEqual(resultFacts(undefined),[]);
});
