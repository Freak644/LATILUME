import React, { useState } from 'react';

export default function FtpHost({ data, run }) {
  const [trusted, trust] = useState(false);
  const ftp = data.ftp;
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
      run('ftp_start', JSON.stringify({
        user: fields.get('user'), password: fields.get('password'),
        limit: Number(fields.get('limit')), port: Number(fields.get('port')),
        ip: data.local, trusted, write: fields.has('write')
      }));
    }}>
      <button type="button" className="secondary" onClick={() => run('ftp_folder', '{}')}>
        {data.ftpFolder ? 'Change approved folder' : 'Select FTP folder'}
      </button>
      <label>Port <input name="port" type="number" min="1024" max="65535" required defaultValue="2121" /></label>
      <label>Concurrent clients <input name="limit" type="number" min="1" max="16" defaultValue="4" required /></label>
      <label>Username <input name="user" required maxLength="64" /></label>
      <label>Unique password <input type="password" autoComplete="new-password" name="password" minLength="12" maxLength="128" required placeholder="12+ characters" /></label>
      <label><input type="checkbox" name="write" /> Allow changes, replacement and deletion</label>
      <label><input type="checkbox" checked={trusted} required onChange={e => trust(e.target.checked)} />
        I trust the LAN on {data.local} and accept unencrypted FTP</label>
      <button disabled={!data.ftpFolder || !trusted}>Start FTP</button>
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
