export const join = (dir, name) => dir ? dir + '/' + name : name;
export const parent = path => path.split('/').slice(0, -1).join('/');
export const capacity = drives => drives.reduce((sum, d) => sum + d.total, 0);
export const delay = (bytes, limit) => limit > 0 ? 1000 * bytes / (limit * 1024) : 0;

// The durable job contains paths and hashes. Partial bytes stay beside the
// destination. After a restart always obtain both grants again before resuming.
export async function transfer(job, call, checkpoint, control, sleep = ms => new Promise(r => setTimeout(r, ms))) {
  const { remote, from, to, source, destination } = job;
  const src = (op, path, extra) => call(remote, { op, path, root: source, ...extra });
  const dst = (op, path, extra) => call(!remote, { op, path, root: destination, ...extra });
  async function check() {
    if (control.cancel) {
      if (job.partial) await dst('discard', job.partial.path, job.partial);
      job.partial = null;
      throw Error('Cancelled');
    }
    if (control.pause) throw Error('Paused');
  }
  const hash = (await src('hash', from)).hash;
  if (job.hash && job.hash !== hash) throw Error('Source changed. Cancel and start again.');
  job.hash = hash;
  checkpoint();
  async function copy(a, b, folder) {
    await check();
    const listing = await dst('list', parent(b));
    const exists = listing.items.find(i => !i.trash && join(parent(b), i.name) === b);
    if (exists && exists.folder !== folder) throw Error('File and folder conflict. Choose another name.');
    if (folder) {
      if (!exists) await dst('mkdir', b);
      const children = (await src('list', a)).items;
      for (const item of children) {
        if (item.trash) throw Error('Restore trash before transferring this folder.');
        await copy(join(a, item.name), join(b, item.name), item.folder);
      }
      return;
    }
    const digest = (await src('hash', a)).hash;
    const previous = exists ? (await dst('hash', b)).hash : null;
    if (exists) {
      if (previous === digest) return;
      if (!job.replace) throw Error('Conflict. Choose replace or a new name.');
    }
    if (job.partial?.path === b && job.partial.previous !== previous)
      throw Error('Destination changed while paused. Cancel and start again.');
    const { offset: start } = await dst('offset', b, { hash: digest });
    let offset = start;
    job.partial = { path: b, hash: digest, previous };
    job.current = a;
    job.bytes = offset;
    checkpoint();
    const item = (await src('list', parent(a))).items.find(i => !i.trash && join(parent(a), i.name) === a);
    if (!item || offset > item.size) throw Error('Invalid partial file. Cancel and retry.');
    job.total = item.size;
    while (offset < item.size || item.size === 0) {
      await check();
      const { written } = await call(remote, {
        op: 'pump', source: { root: source, path: a, offset },
        dest: { root: destination, path: b, hash: digest, offset },
      });
      if (!written && item.size) throw Error('Source truncated.');
      offset += written;
      job.bytes = offset;
      checkpoint();
      let remaining = delay(written, control.limit);
      while (remaining > 0) {
        await check();
        await sleep(Math.min(remaining, 200));
        remaining -= 200;
      }
      if (!item.size) break;
    }
    await check();
    await dst('commit', b, { hash: digest, replace: !!exists && job.replace, previous });
    job.partial = null;
    checkpoint();
  }
  await copy(from, to, job.folder);
  if ((await dst('hash', to)).hash !== hash || (await src('hash', from)).hash !== hash)
    throw Error('Contents differ. Original retained.');
  await check();
  if (job.move) await src('trash', from, { hash });
}
