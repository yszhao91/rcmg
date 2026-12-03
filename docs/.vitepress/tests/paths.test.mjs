import test from 'node:test';
import assert from 'node:assert/strict';
import { resolve } from 'node:path';
import { options } from '../build.mjs';
import { inside, base } from '../paths.mjs';

test('项目子路径与显式资源前置', () => {
  assert.equal(base, '/rcmg/');
  assert.throws(() => options([]), /assets-root/);
  assert.throws(() => options(['--assets-root']), /用法/);
  assert.throws(() => options(['--unknown', 'value']), /用法/);
  assert.deepEqual(options(['--layout', 'xor', '--assets-root', '../asset-stage']),
    { layout: 'xor', 'assets-root': '../asset-stage' });
});

test('路径不得以祖先、同名相邻目录或根目录自身冒充资源', () => {
  const root = resolve('fixture');
  assert.equal(inside(root, resolve(root, 'api/rcmg/index.html')), true);
  assert.equal(inside(root, root), false);
  assert.equal(inside(root, resolve(root, '../fixture-other/file')), false);
  assert.equal(inside(root, resolve(root, '..')), false);
});
