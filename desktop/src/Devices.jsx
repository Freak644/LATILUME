import React, { useCallback, useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

import Hosting from './Hosting';
import FtpHost, { ShareFolder } from './FtpHost';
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

export default function Devices({ onClose }) {
  const [selected, select] = useState(null);
  const [files, setFiles] = useState([]);
  const [data, setData] = useState(null);
  const [error, setError] = useState('');
  const [ip, setIp] = useState('');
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
        if (close) onClose();
      } catch {
        setError('Device controls unavailable. Close Latilume to stop all connections.');
      } finally {
        if (--pending.current === 0) setBusy(false);
      }
    });
  }, [onClose]);

  useEffect(() => {
    run('tick');
    const timer = setInterval(() => run('tick'), 650);
    return () => clearInterval(timer);
  }, [run]);

  const local = data?.interfaces.includes(ip) ? ip : data?.interfaces[0];
  const active = data && data.role !== 'Off';
  const host = data?.trusted.find(peer => peer.id === selected);
  const canHost = active && data.role !== 'Host' && !data.pending;

  return <main className="devices">
    <header>
      <img width="46" height="46" alt="" src="/luma.svg" /> Devices
      <button onClick={() => run('stop', '', true)}>Back &amp; stop LAN</button>
    </header>
    {error && <p role="alert">{error}</p>}
    {data && <>
      <section className="identity">
        <h2>{active ? data.role + ' · ' + data.local : 'Private by default'}</h2>
        <p role="status">{busy ? 'Working…' : data.notice}</p>
        {active && <button onClick={() => run('stop')}>Stop LAN</button>}
      </section>
      <fieldset disabled={busy}>
        {!active && <article>
          <h2>Choose a role on your local network</h2>
          <p>Only enable access on a network you trust. Pairing never grants access to resources.</p>
          {local ? <>
            <label>Local address
              <select value={local} onChange={e => setIp(e.target.value)}>
                {data.interfaces.map(item => <option key={item}>{item}</option>)}
              </select>
            </label>
            <div className="roles">
              {roles.map(([role, description]) => <button key={role} onClick={() => run(role, local)}>
                {role}<small>{description}</small>
              </button>)}
            </div>
          </> : <p>No private IPv4 network available. Connect to Wi-Fi or Ethernet.</p>}
        </article>}
        {active && (data.pending ?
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
        {data.shared && <article><h2>Native folder shared</h2>
          <button onClick={() => run('unshare')}>Stop sharing</button></article>}
        {canHost && host && <Hosting key={host.id + host.address} peer={host} close={() => select(null)} />}
        <article>
          <h2>Trusted devices</h2>
          {!data.trusted.length && <p>No paired devices yet.</p>}
          {data.trusted.map(peer => <div className="peer row" key={peer.id}>
            <div><b>Device {peer.id.slice(0, 12)}</b><p>Last address · {peer.address}</p></div>
            {active && data.role !== 'Host' && !data.pending &&
              <button className="secondary" onClick={() => setAddress(peer.address)}>Use address</button>}
            {canHost && <button disabled={files.includes(peer.id)} onClick={() => setFiles(old => [...old, peer.id])}>Files</button>}
            {active && data.role !== 'Controller' && !data.pending && !data.shared && <ShareFolder peer={peer} run={run} />}
            {canHost && <button onClick={() => select(peer.id)}>Website</button>}
            <button onClick={() => run('revoke', peer.id)}>Revoke</button>
          </div>)}
        </article>
      </fieldset>
      {canHost && files.map(id => {
        const peer = data.trusted.find(p => p.id === id);
        return peer && <Workspace key={id} peer={peer} hosts={data.trusted}
          close={() => setFiles(old => old.filter(item => item !== id))} />;
      })}
      {active && data.role !== 'Controller' && !data.pending && <FtpHost key={data.local} data={data} run={run} />}
    </>}
  </main>;
}
