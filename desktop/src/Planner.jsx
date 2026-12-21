import React, { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

const example = { abi: 'x86_64', download: '0', lan: '5', scratch: '2', installed: '5', ram: '64', internet: '', local: '' };
const fields = { download: 'Download', lan: 'LAN copy', scratch: 'Extra workspace', installed: 'Final size',
  ram: 'Expected RAM', internet: 'Internet speed', local: 'LAN speed' };
const mb = n => n == null ? null : Math.floor(n / 1e6).toLocaleString() + ' MB';

function Readings({ title, rows }) {
  return <article><h2>{title}</h2><dl>{Object.entries(rows).map(([label,value]) =>
    <div key={label}><dt>{label}</dt><dd>{value ?? 'Unknown'}</dd></div>)}</dl></article>;
}

export default function Planner({ close }) {
  const [plan, setPlan] = useState(example);
  const [revision, refresh] = useState(0);
  const [data, setData] = useState(null);
  const [error, setError] = useState(false);
  useEffect(() => {
    let current = true;
    setData(null);
    setError(false);
    const timer = setTimeout(() => invoke('inspect', { plan }).then(value => {
      if (current) setData(value);
    }).catch(() => { if (current) setError(true); }), 150);
    return () => { current = false; clearTimeout(timer); };
  }, [plan, revision]);
  const result = data?.estimate;
  const change = key => e => setPlan({ ...plan, [key]: e.target.value });
  return <main className="planner">
    <header>Deployment planner<button onClick={close}>Home</button></header>
    <section className="identity">
      <strong>Local preview</strong>
      <h1 role="status">{error ? 'Inventory unavailable' : !data ? 'Checking…' :
        result?.verdict ?? 'Check your inputs'}</h1>
      <p>Capacity only. No downloads, sharing or installation.</p>
    </section>
    <section className="cards">
      <Readings title="Hardware inventory" rows={{
        OS: data?.os, ABI: data?.abi, 'CPU threads': data?.cpu, 'Available RAM': mb(data?.memory),
        'Free storage': mb(data?.disk), 'Home write access': data?.permission,
        Network: data?.network, Battery: data?.battery, Charging: data?.charging, Thermal: data?.thermal
      }} />
      {result && <Readings title="Deployment estimate" rows={{
        Download: result.download + ' MB', 'LAN copy': result.lan + ' MB',
        'Temporary peak': result.peak + ' MB', 'Final size': result.installed + ' MB',
        'Expected RAM': result.ram + ' MB', 'Estimated transfer time': result.seconds == null ? null : result.seconds + ' s'
      }} />}
    </section>
    <article>
      <h2>Workload assumptions</h2>
      <p>Start with a sample site. Use whole numbers and positive final size and RAM. Leave speeds blank if unknown. Link speed is not measured throughput.</p>
      <div className="cards">
        <label>Runtime ABI<select value={plan.abi} onChange={change('abi')}>
          {['x86_64','x86','arm64-v8a','armeabi-v7a'].map(v => <option key={v}>{v}</option>)}
        </select></label>
        {Object.entries(fields).map(([key,label]) =>
          <label key={key}>{label} ({['internet','local'].includes(key) ? 'Mbps' : 'MB'})
            <input type="text" inputMode="numeric" maxLength={10} placeholder="Unknown"
              value={plan[key]} onChange={change(key)} /></label>)}
      </div>
      <button onClick={() => refresh(n => n + 1)}>Refresh inventory</button>
    </article>
  </main>;
}
