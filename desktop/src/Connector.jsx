import React, { useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

export default function Connector() {
  const [open, setOpen] = useState(false);
  const [protocol, setProtocol] = useState('SFTP');
  const [legacy, setLegacy] = useState(false);
  const [busy, setBusy] = useState(false);
  const [items, setItems] = useState([]);
  const [message, setMessage] = useState('');
  const [name, setName] = useState('');
  async function execute(e) {
    e.preventDefault();
    const op = e.nativeEvent.submitter.value;
    const request = { ...Object.fromEntries(new FormData(e.currentTarget)), op, protocol, legacy };
    setBusy(true);
    setMessage('');
    try {
      const result = await invoke('connector', { request });
      setItems(result.items || []);
      setMessage(result.error || 'Complete · ' + result.items.length + ' entries');
    } catch (error) { setMessage(String(error)); }
    finally { setBusy(false); }
  }
  return <article className="connector">
    <button disabled={busy} className="secondary" onClick={() => {
      setOpen(!open); setItems([]); setMessage(''); setLegacy(false); setName(''); setProtocol('SFTP');
    }}>{open ? 'Close and clear credentials' : 'External file server'}</button>
    {open && <form autoComplete="off" onSubmit={execute}>
      <p>Each action connects independently. Enter a folder path to browse. Select an entry to fill its name.</p>
      <fieldset disabled={busy} onChange={() => setMessage('')}>
        <label>Protocol <select value={protocol} onChange={e => {
          setProtocol(e.target.value); setLegacy(false); setItems([]);
        }}>
          <option>SFTP</option><option value="FTPS">Explicit FTPS</option><option value="FTP">Legacy FTP · unencrypted</option>
        </select></label>
        {protocol === 'FTP' && <label><input type="checkbox" required checked={legacy} onChange={e => setLegacy(e.target.checked)} />
          Enable unencrypted FTP. Anyone on the network may read credentials and files.</label>}
        <label>Server <input name="host" required /></label>
        <label>Port <input name="port" key={protocol} type="number" min="1" max="65535" required defaultValue={protocol === 'SFTP' ? 22 : 21} /></label>
        {protocol === 'SFTP' && <label>Verified host fingerprint <input name="pin" required placeholder="SHA256:…" /></label>}
        <label>Username <input name="user" required /></label>
        <label>Password <input name="password" type="password" autoComplete="new-password" required /></label>
        <label>Server folder <input name="path" defaultValue="/" required /></label>
        <button value="list">Browse</button>
        <div className="row">{items.map(item => <button type="button" className="secondary" key={item}
          onClick={() => setName(item)}>{item}</button>)}</div>
        <label>Server file name <input name="name" value={name} onChange={e => setName(e.target.value)} /></label>
        <div className="row">
          <button value="upload" disabled={!name}>Upload</button>
          <button value="download" disabled={!name}>Download</button>
        </div>
        <label>New name <input name="new" /></label><button value="rename" disabled={!name}>Rename</button>
      </fieldset>
      <p role="status">{busy ? 'Connecting…' : message}</p>
    </form>}
  </article>;
}
