import React, { useEffect, useState } from 'react';

function password() {
  return Array.from(crypto.getRandomValues(new Uint8Array(16)),byte=>byte.toString(16).padStart(2,'0')).join('');
}

export default function FtpHost({ data, run }) {
  const [trusted, trust] = useState(false);
  const ftp = data.ftp;
  const [secret,setSecret]=useState(password);
  const [reveal,setReveal]=useState(false);
  const policy=data.trusted.find(p=>p.id===data.ftpRequest)?.policy;
  const limited=!!policy?.ftp?.length || !!policy?.future_ftp;
  const volumes=data.volumes.filter(v=>!limited || policy.ftp.includes(v.id) || (policy.future_ftp && v.removable));
  const preference='ftp-volume-'+(data.ftpRequest || 'local');
  const [volume,setVolume]=useState('');
  useEffect(()=>{
    const saved=localStorage.getItem(preference);
    setVolume(volumes.some(v=>v.id===saved) ? saved : limited ? volumes[0]?.id || '' : '');
    trust(false);
  },[preference]);
  const running=!!ftp;
  useEffect(()=>{if(!running){setSecret(password());setReveal(false);trust(false);}},[running]);
  return <article className="ftp">
    <h2>FTP server · {ftp ? 'Running' : 'Off'}</h2>
    <p role="alert">FTP sends passwords and files unencrypted. Use a unique password on a trusted LAN. For private transfers use Files.</p>
    {data.ftpRequest && <p role="status">Device {data.ftpRequest.slice(0, 12)} requests FTP.
      Only you can start it here. <button onClick={() => run('ftp_deny')}>Decline</button></p>}
    {ftp && <section>
      <button onClick={() => run('ftp_stop')}>Stop FTP now</button>
      <h3>{ftp.address}</h3>
      <p>{ftp.write ? 'Read and write' : 'Read only'} · {ftp.clients.length} of {ftp.limit} clients</p>
      {ftp.clients.map(c => <div className="row" key={c.id}>
        Client {c.id} · {c.activity} · {c.bytes.toLocaleString()} bytes
        <button onClick={() => run('ftp_disconnect', String(c.id))}>Disconnect {c.id}</button>
      </div>)}
      <details><summary>Server log</summary>{ftp.logs.map((line,i) => <p key={i}>{line}</p>)}</details>
    </section>}
    <form hidden={!!ftp} autoComplete="off" onSubmit={e => {
      e.preventDefault();
      const fields = new FormData(e.currentTarget);
      if(volume) localStorage.setItem(preference,volume);else localStorage.removeItem(preference);
      run('ftp_start', JSON.stringify({
        user: fields.get('user'), password: fields.get('password'),
        limit: Number(fields.get('limit')), port: Number(fields.get('port')),
        volume:volume || undefined, ip: data.local, requester: data.ftpRequest, trusted, write: fields.has('write')
      }));
    }}>
      <label>FTP export <select value={volume} onChange={e=>setVolume(e.target.value)}>
        {!limited && <option value="">Selected folder</option>}{volumes.map(v=><option key={v.id} value={v.id}>{v.label}</option>)}</select></label>
      <button hidden={!!volume || limited} type="button" className="secondary" onClick={() => run('ftp_folder', '{}')}>
        {data.ftpFolder ? 'Change approved folder' : 'Select FTP folder'}
      </button>
      <label>Port <input name="port" type="number" min="1024" max="65535" required defaultValue="2121" /></label>
      <label>Concurrent clients <input name="limit" type="number" min="1" max="16" defaultValue="4" required /></label>
      <label>Username <input name="user" defaultValue="latilume" required maxLength="64" /></label>
      <label>Unique password <input type={reveal ? "text" : "password"} value={secret} onChange={e=>setSecret(e.target.value)} autoComplete="new-password" name="password" minLength="12" maxLength="128" required placeholder="12+ characters" /></label>
      <button type="button" className="secondary" onClick={()=>setReveal(!reveal)}>{reveal ? "Hide password" : "Show password"}</button>
      <label><input type="checkbox" disabled={limited && !policy.ftpWrite} name="write" /> Allow changes, replacement and deletion</label>
      <label><input type="checkbox" checked={trusted} required onChange={e => trust(e.target.checked)} />
        I trust the LAN on {data.local} and accept unencrypted FTP</label>
      <button disabled={(!volume && (limited || !data.ftpFolder)) || !trusted}>Start FTP</button>
    </form>
  </article>;
}

export function ShareFolder({ peer, run }) {
  const [write, setWrite] = useState(false);
  return <details><summary>Share a folder with this device</summary>
    <label><input type="checkbox" checked={write} onChange={e => setWrite(e.target.checked)} />
      Allow uploads, rename, trash, restore and replacement</label>
    <p>One folder until Stop sharing or Stop LAN. 500 MB quota including trash.</p>
    <button onClick={() => run('native_share', JSON.stringify({ id: peer.id, write, delete: write, quota: 500 }))}>
      Choose and share
    </button>
  </details>;
}
