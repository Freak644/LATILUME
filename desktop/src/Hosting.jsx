import React, { useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

const sample = `<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Latilume · My first site</title>
<style>body{font:1.2rem system-ui;background:#123545;color:white;margin:12vw}
strong{color:#86f2ce}h1{font-size:clamp(2rem,7vw,5rem);line-height:1.1}</style>
<strong>LATILUME / LOCAL SITE</strong>
<h1>Hello from my phone.</h1><p>This page is served by the Android companion.</p></html>`;

export default function Hosting({ peer, close }) {
  const [html, setHtml] = useState(sample);
  const [port, setPort] = useState('8080');
  const [report, setReport] = useState(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const lock = useRef(false);
  const bytes = new TextEncoder().encode(html).length;
  const valid = html.trim() && bytes <= 48000 && Number.isInteger(+port) &&
    +port >= 1024 && +port <= 65535 && +port !== 42561;

  async function command(operation) {
    if (lock.current) return;
    lock.current = true;
    setBusy(true);
    const request = operation === 'start' ? { operation, port: +port, html } : { operation };
    try {
      const result = await invoke('devices', { action: 'site', arg: JSON.stringify({
        id: peer.id, address: peer.address, request
      }) });
      setReport(result.health ? result : null);
      if (operation !== 'status' || result.error) setError(result.error || '');
      if (!result.health && !result.error) setError('No response. Check the host and refresh.');
    } catch {
      setReport(null);
      setError('Connection lost. The page may still be running. Check the phone.');
    } finally {
      lock.current = false;
      setBusy(false);
    }
  }

  useEffect(() => {
    if (!report) return;
    const timer = setTimeout(() => command('status'), 5000);
    return () => clearTimeout(timer);
  }, [report]);

  async function load(file) {
    setHtml('');
    if (!file || file.size > 48000 || !/\.html?$/i.test(file.name)) {
      setError('Choose a single HTML file up to 48,000 bytes.');
      return;
    }
    try {
      setHtml(await file.text());
      setError('');
    } catch { setError('Could not read that page.'); }
  }

  return <article className="hosting">
    <h2>Host a website · {peer.address}</h2>
    <p>On Android choose Host, then Allow hosting for this controller.
      Anyone on the subnet can read the page over HTTP. Use a trusted network.</p>
    <div className="row">
      <label>Standalone HTML<input type="file" accept=".html,.htm" onChange={e => load(e.target.files[0])} /></label>
      <button className="secondary" onClick={() => { setHtml(sample); setError(''); }}>Use sample</button>
    </div>
    <label>Port<input type="number" min="1024" max="65535" value={port} onChange={e => setPort(e.target.value)} /></label>
    <p>{html === sample ? 'Sample site' : 'Selected page'} · {bytes.toLocaleString()} bytes over LAN · No download or disk staging.
      The phone checks for low memory and at least 4 MB available before granting hosting. Runtime overhead and transfer time are unknown.</p>
    {!valid && <p role="alert">Use a nonempty page up to 48,000 bytes and port 1024–65535 except 42561.</p>}
    <div className="row">
      <button disabled={busy || !valid} onClick={() => command('start')}>Start site</button>
      <button disabled={busy} onClick={() => { setError(''); command('status'); }}>Refresh status</button>
      <button disabled={busy} onClick={() => command('stop')}>Stop site</button>
      <button className="secondary" onClick={close}>Close controls</button>
    </div>
    {error && <p role="alert">{error}</p>}
    {report && <section aria-live="polite">
      <b>{report.health} · {report.hits} requests served</b>
      {report.url && <p>{report.url} · {report.bytes} bytes</p>}
      <ol>{report.logs?.map((line,index) => <li key={index}>{line}</li>)}</ol>
    </section>}
    <small>Closing controls or leaving Devices keeps hosting active. Stop LAN on the phone ends the grant.</small>
  </article>;
}
