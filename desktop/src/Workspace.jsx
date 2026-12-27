import React, { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { capacity, join, parent, transfer } from './transfers';

const format = n => n >= 1e9 ? (n / 1e9).toFixed(2) + ' GB' : n.toLocaleString() + ' B';
async function device(action, arg = '') {
  const result = await invoke('devices', { action, arg });
  if (result.error) throw Error(result.error);
  return result;
}

function Thumbnail({load,path}) {
  const element=useRef(null);
  const [url,setUrl]=useState('');
  useEffect(()=>{
    let active=true;
    const observer=new IntersectionObserver(entries=>{
      if(!entries.some(entry=>entry.isIntersecting))return;
      observer.disconnect();
      load(path).then(image=>{
        if(active && image.png) setUrl('data:image/png;base64,'+btoa(String.fromCharCode(...image.png)));
      }).catch(()=>{});
    });
    observer.observe(element.current);
    return ()=>{active=false;observer.disconnect();};
  },[path]);
  return <span className="thumbnail" ref={element} aria-hidden="true">{url && <img alt="" width="32" height="32" src={url}/>}</span>;
}

function Pane({ drive, remote, open, edit, enqueue, locked, drop, label, keyboard, more, thumbnail }) {
  const [sort, setSort] = useState('name');
  const [name, setName] = useState('');
  const [filter, setFilter] = useState('');
  const [selection,setSelection] = useState('');
  const [page,setPage] = useState(0);
  useEffect(() => {setPage(0);setSelection('');},[drive.path,filter]);
  const { path, items, write } = drive;
  const sorted = items.filter(item => item.name.toLowerCase().includes(filter.toLowerCase())).sort((a, b) => sort === 'name' ? a.name.localeCompare(b.name) : b.size - a.size);
  const valid = !!name && !/[\\/]/.test(name) && !['.', '..'].includes(name);
  const currentPage=Math.min(page,Math.max(0,Math.ceil(sorted.length/40)-1));
  const selected=items.find(item => item.name===selection && !item.trash && !item.volume);
  return <section tabIndex={0} aria-label={label+' file pane'} onKeyDown={e => {
    if(locked || !drive.online || !(e.ctrlKey || e.metaKey) || e.target.matches('input,select,textarea')) return;
    const key=e.key.toLowerCase();
    if(['c','x','v'].includes(key) && (key==='v' || selected)){
      e.preventDefault(); keyboard(key,selected);
    }
  }} onDragOver={e => e.preventDefault()} onDrop={e => { e.preventDefault(); drop(remote); }}>
    <h3>{label} · {drive.online ? 'Online' : 'Offline'}</h3>
    {drive.error && <p role="alert">{drive.error}</p>}
    {drive.catalog ? <p>Approved volumes</p> : <p>{format(drive.total)} total · {format(drive.used)} used · {format(drive.free)} free</p>}
    <p>Quota {drive.quota ? format(drive.quota) : 'unlimited'} · {write ? 'Writable' : 'Read only'}</p>
    <b>/{path}</b>
    <div className="row">
      <button disabled={!path || locked} onClick={() => open(parent(path))}>Up</button>
      <select aria-label={'Sort ' + label} value={sort} onChange={e => setSort(e.target.value)}>
        <option value="name">Name</option><option value="size">Largest first</option>
      </select>
    </div>
    <label>Find in listing <input type="search" value={filter} onChange={e => setFilter(e.target.value)}/></label>
    <fieldset disabled={locked || !drive.online}>
      {write && <div className="row">
        <input value={name} placeholder="New name" aria-label={'New name in ' + label} onChange={e => setName(e.target.value)} />
        <button disabled={!valid} onClick={() => edit('mkdir', name)}>New folder</button>
      </div>}
      {!sorted.length && <p>Empty folder</p>}
      {sorted.slice(currentPage*40,currentPage*40+40).map(item => <div tabIndex={0} onFocus={() => setSelection(item.name)} onClick={() => setSelection(item.name)} className={selection===item.name ? "entry selected" : "entry"} key={item.name + '/' + item.trash}
        draggable={!item.trash && !locked} onDragStart={e => { e.dataTransfer.setData('text/plain', item.name); drop(remote, item); }}
        onDragEnd={() => drop(null)}>
        {item.trash ? <><p>Trash · {item.name}</p><button disabled={!write} onClick={() => edit('restore', item.name)}>Restore</button></> :
          <>
            {item.folder ? <button className="secondary" onClick={() => open(join(path, item.name))}>Folder · {item.name}</button> :
              <p>{item.name} · {format(item.size)}</p>}
            {!item.folder && item.size<=24576 && item.name.toLowerCase().endsWith('.png') && <Thumbnail key={drive.root+item.name} path={join(path,item.name)} load={thumbnail}/>}
            <div className="row">
              {!item.volume && <button onClick={() => enqueue(item)}>{remote ? 'Download' : 'Upload'}</button>}
              {drive.delete && <button onClick={() => enqueue(item, true)}>Move</button>}
              {write && <button disabled={!valid} onClick={() => edit('rename', item.name, name)}>Rename</button>}
              {drive.delete && <button className="secondary" onClick={() => edit('trash', item.name)}>Trash</button>}
            </div>
          </>}
      </div>)}
    </fieldset>
    {sorted.length>40 && <div className="row"><button disabled={!currentPage} onClick={() => setPage(currentPage-1)}>Previous</button>
      <span>Page {currentPage+1} of {Math.ceil(sorted.length/40)}</span><button disabled={(currentPage+1)*40>=sorted.length} onClick={() => setPage(currentPage+1)}>Next</button></div>}
    {drive.next!=null && <button disabled={locked || !drive.online} onClick={more}>Load more entries</button>}
  </section>;
}

export default function Workspace({ peer, hosts, close, transfers }) {
  const [partner, setPartner] = useState('');
  const [busy, setBusy] = useState(false);
  return <article className="workspace">
    <div className="row">
      <h2>{transfers ? 'Transfers' : 'Files'} · {peer.id.slice(0, 12)}</h2>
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
    <Panel transfers={transfers} key={partner} peer={peer} partner={partner} busy={busy} setBusy={setBusy} />
  </article>;
}

function Panel({ peer, partner, busy, setBusy, transfers }) {
  const key = 'transfers-' + peer.id + (partner ? '-' + partner : '');
  const [jobs, setJobs] = useState(() => JSON.parse(localStorage.getItem(key) || '[]')
    .map(j => ({ ...j, status: j.status === 'Running' ? 'Paused' : j.status })));
  const [drives, setDrives] = useState([]);
  const [error, setError] = useState('');
  const [mode, setMode] = useState('stop');
  const [limit, setLimit] = useState('0');
  const drag = useRef(null);
  const clipboard = useRef(null);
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
        return { ...await call(!!i, { op: 'list', path, limit:256 }), path, online: true };
      } catch (e) {
        setError(String(e));
        if(drives[i]?.path===path) return {...drives[i],online:false,error:'Stale listing · '+String(e)};
        return { items: [], total: 0, used: 0, free: 0, path, online: false, error: String(e) };
      }
    }));
    setDrives(next);
  }
  function enqueue(i, item, move = false, origin = drives[i]) {
    const source = origin, dest = drives[1 - i];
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
    {drives.length === 2 && !transfers && <>
      {drives.every(d => Number.isFinite(d.total)) && <p>Connected capacity · {format(capacity(drives))}</p>}
      <label>Conflicts <select value={mode} onChange={e => setMode(e.target.value)}>
        <option value="stop">Skip</option><option value="both">Keep both</option><option value="replace">Replace matching files</option>
      </select></label>
      <div className="panes">{drives.map((d, i) =>
        <Pane key={i} drive={d} remote={!!i} label={i ? peer.id.slice(0, 12) : partner.slice(0, 12) || 'Ubuntu'} locked={busy}
          thumbnail={path=>call(!!i,{op:'thumbnail',path,root:d.root})}
          more={() => perform(async () => {
            const page=await call(!!i,{op:'list',path:d.path,root:d.root,offset:d.next,limit:256});
            setDrives(prev=>prev.map((drive,n)=>i===n ? {...drive,...page,items:[...drive.items,...page.items]} : drive));
          })}
          keyboard={(key,item) => {
            if(key==='v'){
              const stored=clipboard.current;
              if(stored && stored.i!==i) enqueue(stored.i,stored.item,stored.move,stored.source);
            } else if(item && (key==='c' || d.delete)) clipboard.current={i,item,source:d,move:key==='x'};
          }}
          drop={drop} enqueue={(item, move) => enqueue(i, item, move)}
          open={path => perform(() => refresh(drives.map((x, n) => i === n ? path : x.path)))}
          edit={(op, name, to) => perform(async () => {
            await call(!!i, { op, path: join(d.path, name), root: d.root, to });
            await refresh();
          })} />)}</div>
    </>}
    <h3>Transfer queue</h3>
    {!jobs.length && <p>No transfers queued for these hosts.</p>}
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
