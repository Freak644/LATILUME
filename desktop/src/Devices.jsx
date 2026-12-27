import React, { useCallback, useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

import Hosting from './Hosting';
import FtpHost, { ShareFolder } from './FtpHost';
import RemoteFtp from './RemoteFtp';
import Permissions from './Permissions';
import Workspace from './Workspace';

const roles = [
  ['Controller', 'Find hosts and connect to them.'],
  ['Host', 'Respond to discovery and accept requests.'],
  ['Hybrid', 'Find hosts and accept requests.'],
];

function Pairing({ pending, run }) {
  const [code, setCode] = useState('');
  return <article>
    <h2>Pair with {pending.address}</h2>
    <p>Enter this code on the other device within {pending.seconds}s.</p>
    <output className="pair-code">{pending.code}</output>
    {pending.confirmed ? <p>Waiting for the other device to confirm…</p> :
      <form className="row" onSubmit={e => { e.preventDefault(); run('confirm', code); }}>
        <input aria-label="Code from the other device" placeholder="Other device’s code"
          inputMode="numeric" autoComplete="off" maxLength={6} pattern="[0-9]{6}" required
          value={code} onChange={e => setCode(e.target.value.replace(/\D/g, ''))} />
        <button>Confirm</button>
      </form>}
    <button className="secondary" onClick={() => run('cancel')}>Cancel pairing</button>
  </article>;
}

export default function Devices({ page, navigate, onState }) {
  const [selected, select] = useState(null);
  const [files, setFiles] = useState([]);
  const [fileTab, setFileTab] = useState('');
  const [data, setData] = useState(null);
  const [error, setError] = useState('');
  const [ip, setIp] = useState('');
  const [login,setLogin]=useState(false);
  useEffect(()=>{
    if(page==='Settings') invoke('launch_at_login',{enabled:null}).then(setLogin).catch(e=>setError(String(e)));
  },[page]);
  const [address, setAddress] = useState('');
  const [busy, setBusy] = useState(false);
  const queue = useRef(Promise.resolve());
  const pending = useRef(0);

  // Keep Stop ordered after any in-flight command. Never queue missed ticks.
  const run = useCallback((action, arg = '', close = false) => {
    if (action === 'tick' && pending.current) return;
    pending.current++;
    if (action !== 'tick') setBusy(true);
    queue.current = queue.current.then(async () => {
      try {
        const result = await invoke('devices', { action, arg });
        setError('');
        setData(result);
        onState(result);
      } catch {
        setError('Device controls unavailable. Close Latilume to stop all connections.');
      } finally {
        if (--pending.current === 0) setBusy(false);
      }
    });
  }, [onState]);

  useEffect(() => {
    run('tick');
    const timer = setInterval(() => run('tick'), 650);
    return () => clearInterval(timer);
  }, [run]);

  const local = data?.interfaces.includes(ip) ? ip : data?.interfaces[0];
  const active = data && data.role !== 'Off';
  const host = data?.trusted.find(peer => peer.id === selected);
  const canHost = active && data.role !== 'Host' && !data.pending;

  const devices = page === 'Devices';
  const storage = page === 'Files' || page === 'Transfers';
  const hostPage = page === 'Web Hosting';
  const permissions = page === 'Permissions';
  const settings = page === 'Settings';
  const ftpPage = page === 'FTP Server';
  return <main className="devices" hidden={!(devices || storage || hostPage || permissions || settings || ftpPage)}>
    <h1>{page}</h1>
    {error && <p role="alert">{error}</p>}
    {data && <>
      <p role="status">{busy ? 'Working…' : data.notice}</p>
      {settings && <article><h2>Startup</h2><label><input type="checkbox" checked={login} onChange={e=>{
        invoke('launch_at_login',{enabled:e.target.checked}).then(setLogin).catch(error=>setError(String(error)));
      }}/>Launch Latilume after desktop sign-in</label><p>Only grants explicitly enabled for automatic access resume on their approved network.</p></article>}
      {active && settings && <button onClick={() => run('stop')}>Stop LAN</button>}
      {!active && ftpPage && <article><h2>This device · FTP off</h2><p>FTP sends credentials and files unencrypted. Select a trusted LAN and approve a folder on the host before starting.</p></article>}
      {!active && storage && <article><h2>{page==='Files' ? 'Accessible volumes' : 'Transfer queue'}</h2><p>{page==='Files' ? 'Connect to a paired host to browse its approved folders.' : 'Connect to the original hosts to resume saved transfers.'}</p></article>}
      {!active && !devices && !settings && <button className="secondary" onClick={() => navigate('Devices')}>Set up LAN access</button>}
      <fieldset disabled={busy}>
        {!active && (devices || settings) && <article>
          <h2>Private by default</h2>
          <p>Only enable access on a network you trust. Pairing never grants access to resources.</p>
          {local ? <>
            <p>Trusted LAN interface · {local}</p>
            {settings && <details><summary>Advanced network settings</summary><label>Local address
              <select value={local} onChange={e => setIp(e.target.value)}>
                {data.interfaces.map(item => <option key={item}>{item}</option>)}
              </select>
            </label>
            <div className="roles">
              {roles.map(([role, description]) => <button key={role} onClick={() => run(role, local)}>
                {role}<small>{description}</small>
              </button>)}
            </div></details>}
            <div className="roles">
              <button onClick={() => run('Host', local)}>Set up as a host</button>
              <button onClick={() => run('Controller', local)}>Use this device as a controller</button>
              <button onClick={() => run('Hybrid',local)}>Use both</button>
            </div>
          </> : <p>No private IPv4 network available. Connect to Wi-Fi or Ethernet.</p>}
        </article>}
        {active && devices && (data.pending ?
          <Pairing key={data.pending.code} pending={data.pending} run={run} /> :
          <>
            {data.role !== 'Controller' && <article>
              <h2>Receive a connection</h2>
              <p>{data.invite ? 'Ready for one request · ' + data.invite + 's remaining' :
                'Trusted devices can reconnect. Open pairing to add one new device.'}</p>
              {data.invite ? <button onClick={() => run('cancel')}>Cancel pairing</button> :
                <button onClick={() => run('invite')}>Open pairing</button>}
            </article>}
            {data.role !== 'Host' && <article>
              <h2>Connect to a host</h2>
              <p>For a first connection, open pairing on the other device first.</p>
              <div className="row">
                <button className="secondary" onClick={() => run('scan')}>Find hosts</button>
                {data.nearby.map(item => <button key={item} className="secondary"
                  onClick={() => setAddress(item)}>{item}</button>)}
              </div>
              <div className="row">
                <input aria-label="Host IPv4 address" placeholder="Host IPv4 address" autoComplete="off"
                  value={address} onChange={e => setAddress(e.target.value)} />
                <button disabled={!address} onClick={() => run('pair', address)}>Pair</button>
                <button disabled={!address} onClick={() => run('reconnect', address)}>Reconnect</button>
              </div>
            </article>}
          </>)}
        {permissions && data.shared && <article><h2>Native folder shared</h2>
          <button onClick={() => run('unshare')}>Stop sharing</button></article>}
        {hostPage && canHost && host && <Hosting key={host.id + host.address} peer={host} close={() => select(null)} />}
        <article hidden={!(devices || permissions || storage || hostPage)}>
          <h2>Trusted devices</h2>
          {!data.trusted.length && <p>No paired devices yet.</p>}
          {data.trusted.map(peer => <div className="peer row" key={peer.id}>
            <div><b>Device {peer.id.slice(0, 12)}</b><p>Last address · {peer.address}</p></div>
            {devices && active && data.role !== 'Host' && !data.pending &&
              <button className="secondary" onClick={() => setAddress(peer.address)}>Use address</button>}
            {storage && canHost && <button onClick={() => {setFiles(old => old.includes(peer.id) ? old : [...old,peer.id]);setFileTab(peer.id);}}>Open files</button>}
            {permissions && active && data.role !== 'Controller' && !data.pending && <Permissions key={JSON.stringify(peer.policy)} peer={peer} data={data} run={run} />}
            {permissions && active && data.role !== 'Controller' && !data.pending && !data.shared && <ShareFolder peer={peer} run={run} />}
            {hostPage && canHost && <button onClick={() => select(peer.id)}>Website</button>}
            {devices && <button onClick={() => run('revoke', peer.id)}>Revoke</button>}
          </div>)}
        </article>
      </fieldset>
      <div hidden={!storage}>{canHost && files.length>0 && <nav className="host-tabs" aria-label="Open hosts">{['',...files].map(id=>
        <button key={id} aria-current={fileTab===id?'page':undefined} onClick={()=>setFileTab(id)}>{id ? id.slice(0,12) : 'All hosts'}</button>)}</nav>}{canHost && files.map(id => {
        const peer = data.trusted.find(p => p.id === id);
        return peer && <div key={id} hidden={!!fileTab && fileTab!==id}><Workspace transfers={page==='Transfers'} peer={peer} hosts={data.trusted}
          close={() => {setFiles(old => old.filter(item => item !== id)); if(fileTab===id) setFileTab('');}} /></div>;
      })}</div>
      {ftpPage && canHost && data.trusted.map(peer => <RemoteFtp key={peer.id} peer={peer}/>)}
      {ftpPage && active && data.role !== 'Controller' && !data.pending && <FtpHost key={data.local} data={data} run={run} />}
    </>}
  </main>;
}
