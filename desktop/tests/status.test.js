import test from 'node:test';
import assert from 'node:assert/strict';
import { describeSpace } from '../src/space.js';

test('available capacity is shown in decimal units', () => {
  assert.deepEqual(describeSpace({ available: 2500000000, total: 10000000000 }),
    { label: '2.5 GB available of 10 GB', percent: 25 });
  assert.equal(describeSpace({ available: 0, total: 20 }).percent, 0);
});

test('denied and invalid readings have no bar', () => {
  for (const data of [null, { total: 0, available: 0 }, { total: 1, available: 2 }]) {
    assert.equal(describeSpace(data), null);
  }
});
