import React, { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { capacity, join, parent, transfer } from './transfers';

const format = n => n >= 1e9 ? (n / 1e9).toFixed(2) + ' GB' : n.toLocaleString() + ' B';
async function device(action, arg = '') {
  const result = await invoke('devices', { action, arg });
  if (result.error) throw Error(result.error);
  return result;
}

function Pane({ drive, remote, open, edit, enqueue, locked, drop, label }) {
  const [sort, setSort] = useState('name');
  const [name, setName] = useState('');
  const { path, items, write } = drive;
  const sorted = [...items].sort((a, b) => sort === 'name' ? a.name.localeCompare(b.name) : b.size - a.size);
  const valid = !!name && !/[\\/]/.test(name) && !['.', '..'].includes(name);
  return <section onDragOver={e => e.preventDefault()} onDrop={e => { e.preventDefault(); drop(remote); }}>
    <h3>{label} · {drive.online ? 'Online' : 'Offline'}</h3>
    {drive.error && <p role="alert">{drive.error}</p>}
    <p>{format(drive.total)} total · {format(drive.used)} used · {format(drive.free)} free</p>
    <p>Quota {drive.quota ? format(drive.quota) : 'unlimited'} · {write ? 'Writable' : 'Read only'}</p>
    <b>/{path}</b>
    <div className="row">
      <button disabled={!path || locked} onClick={() => open(parent(path))}>Up</button>
      <select aria-label={'Sort ' + label} value={sort} onChange={e => setSort(e.target.value)}>
        <option value="name">Name</option><option value="size">Largest first</option>
      </select>
    </div>
    <fieldset disabled={locked || !drive.online}>
      {write && <div className="row">
        <input value={name} placeholder="New name" aria-label={'New name in ' + label} onChange={e => setName(e.target.value)} />
        <button disabled={!valid} onClick={() => edit('mkdir', name)}>New folder</button>
      </div>}
      {!sorted.length && <p>Empty folder</p>}
      {sorted.map(item => <div className="entry" key={item.name + '/' + item.trash}
        draggable={!item.trash && !locked} onDragStart={e => { e.dataTransfer.setData('text/plain', item.name); drop(remote, item); }}
        onDragEnd={() => drop(null)}>
        {item.trash ? <><p>Trash · {item.name}</p><button disabled={!write} onClick={() => edit('restore', item.name)}>Restore</button></> :
          <>
            {item.folder ? <button className="secondary" onClick={() => open(join(path, item.name))}>Folder · {item.name}</button> :
              <p>{item.name} · {format(item.size)}</p>}
            <div className="row">
              <button onClick={() => enqueue(item)}>{remote ? 'Download' : 'Upload'}</button>
              {drive.delete && <button onClick={() => enqueue(item, true)}>Move</button>}
              {write && <button disabled={!valid} onClick={() => edit('rename', item.name, name)}>Rename</button>}
              {drive.delete && <button className="secondary" onClick={() => edit('trash', item.name)}>Trash</button>}
            </div>
          </>}
      </div>)}
    </fieldset>
  </section>;
}

export default function Workspace({ peer, hosts, close }) {
  const [partner, setPartner] = useState('');
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState('');
  return <article className="workspace">
    <div className="row">
      <h2>Files · {peer.id.slice(0, 12)}</h2>
      <button disabled={busy} className="secondary" onClick={close}>Close panel</button>
    </div>
    <label>Left pane
      <select disabled={busy} value={partner} onChange={e => setPartner(e.target.value)}>
        <option value="">This computer</option>
        {hosts.filter(p => p.id !== peer.id).map(p => <option key={p.id} value={p.id}>
          Device {p.id.slice(0, 12)} · {p.address}
        </option>)}
      </select>
    </label>
    <p>Drag between panes or use the copy buttons, then start the queue. Changing the left pane switches to its saved queue.</p>
    <Panel key={partner} peer={peer} partner={partner} busy={busy} setBusy={setBusy} />
    <details><summary>Request unencrypted FTP access</summary>
      <p>The host must authorize and start its server. Files uses encrypted native transfers.</p>
      <button onClick={async () => {
        try { await device('ftp_request', peer.id); setNotice('Request sent. Check with the host for approval.'); }
        catch { setNotice('Request unavailable. Check the host connection and FTP status.'); }
      }}>Ask host to start FTP</button>
      <p role="status">{notice}</p>
    </details>
  </article>;
}

function Panel({ peer, partner, busy, setBusy }) {
  const key = 'transfers-' + peer.id + (partner ? '-' + partner : '');
  const [jobs, setJobs] = useState(() => JSON.parse(localStorage.getItem(key) || '[]')
    .map(j => ({ ...j, status: j.status === 'Running' ? 'Paused' : j.status })));
  const [drives, setDrives] = useState([]);
  const [error, setError] = useState('');
  const [mode, setMode] = useState('stop');
  const [limit, setLimit] = useState('0');
  const drag = useRef(null);
  const control = useRef({});
  useEffect(() => () => { control.current.pause = true; device('close_files', peer.id).catch(() => {}); }, [peer.id]);
  function save(next = jobs) {
    localStorage.setItem(key, JSON.stringify(next));
    setJobs([...next]);
  }
  async function call(remote, request) {
    return device('files', JSON.stringify({ peer: peer.id, partner, remote, request }));
  }
  async function perform(fn) {
    setBusy(true);
    setError('');
    try { await fn(); } catch (e) { setError(String(e)); }
    finally { setBusy(false); }
  }
  async function refresh(paths = drives.map(d => d.path)) {
    const next = await Promise.all(paths.map(async (path, i) => {
      try {
        return { ...await call(!!i, { op: 'list', path }), path, online: true };
      } catch (e) {
        setError(String(e));
        return { items: [], total: 0, used: 0, free: 0, path, online: false, error: String(e) };
      }
    }));
    setDrives(next);
  }
  function enqueue(i, item, move = false) {
    const source = drives[i], dest = drives[1 - i];
    if (!source.online || !dest.online || !dest.write) return setError('Connect both folders and enable writing on the destination.');
    let name = item.name;
    const exists = () => dest.items.some(x => !x.trash && x.name === name);
    if (exists() && mode === 'stop') return setError('Skipped conflict. Change the conflict choice to continue.');
    if (mode === 'both') while (exists()) name = 'Copy of ' + name;
    save([...jobs, { remote: !!i, from: join(source.path, item.name), to: join(dest.path, name),
      folder: item.folder, source: source.root, destination: dest.root, move,
      replace: mode === 'replace', status: 'Queued' }]);
    setError('');
  }
  function drop(remote, item) {
    if (item) drag.current = { remote, item };
    else if (remote !== null && !busy && drag.current && drag.current.remote !== remote)
      enqueue(Number(!remote), drag.current.item);
    if (!item) drag.current = null;
  }
  function run(list, cancel = false) {
    perform(async () => {
      control.current = { limit: Number(limit), cancel };
      for (const job of list) {
        const a = Number(job.remote);
        if (drives[a]?.root !== job.source || drives[1 - a]?.root !== job.destination)
          throw Error('Reselect the original folders first.');
        job.status = 'Running';
        save();
        try {
          if (cancel) {
            if (job.partial) await call(!job.remote, { op: 'discard', root: job.destination, ...job.partial });
            job.status = 'Cancelled';
          } else {
            await transfer(job, call, save, control.current);
            job.status = 'Verified';
          }
        } catch (e) {
          job.status = e.message || 'Interrupted';
          save();
          break;
        }
        save();
      }
      await refresh();
    });
  }
  const queued = jobs.filter(j => j.status === 'Queued');
  return <section>
    <div className="row">
      {!partner && <button disabled={busy} onClick={() => perform(async () => {
        await device('choose', JSON.stringify({ peer: peer.id }));
        await refresh(['', '']);
      })}>Choose local folder</button>}
      <button disabled={busy} onClick={() => perform(() => refresh(drives.length ? drives.map(d => d.path) : ['', '']))}>
        {busy ? 'Working…' : 'Connect / refresh'}
      </button>
      <button disabled={busy || !drives.length} onClick={() => perform(() => refresh(['', '']))}>Reload roots</button>
    </div>
    {error && <p role="alert">{error}</p>}
    {drives.length === 2 && <>
      <p>Connected capacity · {format(capacity(drives))}</p>
      <label>Conflicts <select value={mode} onChange={e => setMode(e.target.value)}>
        <option value="stop">Skip</option><option value="both">Keep both</option><option value="replace">Replace matching files</option>
      </select></label>
      <div className="panes">{drives.map((d, i) =>
        <Pane key={i} drive={d} remote={!!i} label={i ? peer.id.slice(0, 12) : partner.slice(0, 12) || 'Ubuntu'} locked={busy}
          drop={drop} enqueue={(item, move) => enqueue(i, item, move)}
          open={path => perform(() => refresh(drives.map((x, n) => i === n ? path : x.path)))}
          edit={(op, name, to) => perform(async () => {
            await call(!!i, { op, path: join(d.path, name), root: d.root, to });
            await refresh();
          })} />)}</div>
    </>}
    <h3>Transfer queue</h3>
    <label>KiB/s (0 unlimited) <input type="number" min="0" disabled={busy} value={limit} onChange={e => setLimit(e.target.value)} /></label>
    <button disabled={!queued.length || busy} onClick={() => run(queued)}>Start queue</button>
    {jobs.map((j, n) => <section className="entry" key={n}>
      <b>{j.move ? 'Move' : 'Copy'} {j.remote ? 'to left pane' : 'to right pane'} · {j.from} → {j.to}</b>
      <p role="status">{j.status}</p>
      {j.status === 'Running' ? <>
        <p>{j.current} · {format(j.bytes || 0)} / {format(j.total || 0)}</p>
        <progress aria-label="Current file" max={j.total || 1} value={j.bytes || 0} />
        <button onClick={() => { control.current.pause = true; }}>Pause</button>
        <button onClick={() => { control.current.cancel = true; }}>Cancel</button>
      </> : ['Verified', 'Cancelled'].includes(j.status) ?
        <button disabled={busy} onClick={() => save(jobs.filter(x => x !== j))}>Clear</button> :
        <><button disabled={busy} onClick={() => run([j])}>Resume / retry</button>
          <button disabled={busy} onClick={() => run([j], true)}>Cancel</button></>}
    </section>)}
  </section>;
}
