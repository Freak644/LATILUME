import { test } from 'node:test';
import assert from 'node:assert/strict';
import { capacity, transfer, delay } from '../src/transfers.js';

test('drive totals are distinct from quota and free space', () => {
  assert.equal(capacity([{ total: 500e9, free: 45e9 }, { total: 250e9, quota: 400e6 }]), 750e9);
  assert.equal(delay(49152, 48), 1000);
});
function fixture() {
  const job = { remote: false, from: 'folder', to: 'folder', folder: true, move: true };
  const control = {};
  const log = [];
  const state = { offset: 0, log, job, control };
  state.call = async (remote, q) => {
    log.push(q.op);
    switch (q.op) {
      case 'hash': return { hash: !remote && state.changed ? 'changed' : 'same' };
      case 'list': return { items: remote ? [] : [{ name: 'child', size: 8, folder: false }] };
      case 'offset': return { offset: state.offset };
      case 'pump':
        assert.equal(q.source.offset, state.offset);
        if (state.full) throw Error('Full');
        state.offset += 4;
        Object.assign(control, state.afterBlock);
        return { written: 4 };
      case 'commit': state.changed = state.changeAfterCommit; break;
      case 'trash': assert.equal(q.hash, 'same'); break;
    }
    return {};
  };
  state.run = () => transfer(JSON.parse(JSON.stringify(state.job)), state.call, () => {}, control);
  return state;
}
test('pause persists a resumable nested move and trash follows verification', async () => {
  const f = fixture();
  f.afterBlock = { pause: true };
  await assert.rejects(transfer(f.job, f.call, () => {}, f.control), /Paused/);
  assert.equal(f.job.bytes, 4);
  assert(!f.log.includes('trash'));
  f.afterBlock = {};
  f.control.pause = false;
  await f.run();
  assert.deepEqual(f.log.slice(-4), ['commit', 'hash', 'hash', 'trash']);
});
test('cancel discards partial, changed source and full disk retain original', async () => {
  for (const option of [{ afterBlock: { cancel: true } }, { full: true }, { changeAfterCommit: true }]) {
    const f = Object.assign(fixture(), option);
    await assert.rejects(f.run(), /Cancelled|Full|retained/);
    assert(!f.log.includes('trash'));
    if (option.afterBlock) assert.deepEqual(f.log.slice(-2), ['pump', 'discard']);
  }
});

test('a changed destination invalidates an interrupted replacement before any write', async () => {
  const job = {
    remote: true, from: 'input', to: 'output', folder: false, replace: true,
    partial: { path: 'output', hash: 'source', previous: 'earlier' },
  };
  const call = async (remote, q) => {
    if (q.op === 'list') return { items: [{ name: 'output', folder: false }] };
    if (q.op === 'hash') return { hash: remote ? 'source' : 'edited' };
    assert.fail('Unexpected write');
  };
  await assert.rejects(transfer(job, call, () => {}, {}), /Destination changed/);
  job.replace = false;
  await assert.rejects(transfer(job, call, () => {}, {}), /Conflict/);
});

test('empty downloads still stage and verify before moving the source', async () => {
  const ops = [];
  const job = { remote: true, from: 'empty', to: 'empty', folder: false, move: true };
  const call = async (remote, q) => {
    ops.push(q.op);
    if (q.op === 'list') return { items: remote ? [{ name: 'empty', size: 0 }] : [] };
    if (q.op === 'hash') return { hash: 'empty' };
    if (q.op === 'offset') return { offset: 0 };
    if (q.op === 'pump') return { written: 0 };
    return {};
  };
  await transfer(job, call, () => {}, {});
  assert.deepEqual(ops.slice(-5), ['pump', 'commit', 'hash', 'hash', 'trash']);
});
