import Planner from './Planner';
import React, { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { invoke } from '@tauri-apps/api/core';
import { describeSpace } from './space';
import './style.css';
import { Catalog, groups, available } from './Catalog';
import Setup from './Setup';
import NetworkOverview from './NetworkOverview';
import Devices from './Devices';

function Resource({ title, reading, loading }) {
  const space = describeSpace(reading);
  return <article>
    <h2>{title}</h2>
    {space ? <>
      <progress aria-label={title + ' available'} max="100" value={space.percent} />
      <p>{space.label}</p>
    </> : <p>{loading ? 'Checking…' : 'Unavailable'}</p>}
  </article>;
}

function Home() {
  const [page, setPage] = useState('Overview');
  const [query, setQuery] = useState('');
  const [sidebar, setSidebar] = useState(true);
  const [lan, setLan] = useState(null);
  const [activity,setActivity] = useState([]);
  useEffect(() => {
    if (!lan?.notice) return;
    const entry={message:lan.notice,time:new Date().toLocaleTimeString()};
    setActivity(previous => [entry,...previous].slice(0,12));
  },[lan?.notice]);
  const [pins, setPins] = useState(() => {
    try { return JSON.parse(localStorage.getItem('tool-pins')) || []; } catch { return []; }
  });
  function navigate(name) { setQuery(''); setPage(name); }
  function pin(name) {
    const next = pins.includes(name) ? pins.filter(x => x !== name) : [...pins,name];
    setPins(next); localStorage.setItem('tool-pins',JSON.stringify(next));
  }
  const [showName, setShowName] = useState(false);
  const [revision, setRevision] = useState(0);
  const [status, setStatus] = useState(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let current = true;
    setLoading(true);
    invoke('snapshot', { showName }).then(data => {
      if (current) setStatus({ ...data, time: new Date().toLocaleTimeString() });
    }).catch(() => {
      if (current) setStatus(null);
    }).finally(() => {
      if (current) setLoading(false);
    });
    return () => { current = false; };
  }, [revision, showName]);

  useEffect(() => {
    const open = event => {
      if (event.ctrlKey && event.key.toLowerCase() === 'k') {
        event.preventDefault(); document.getElementById('tool-search').focus();
      }
      if (event.ctrlKey && event.key.toLowerCase() === 'i') {
        event.preventDefault(); navigate('Resources');
      }
    };
    window.addEventListener('keydown', open);
    return () => window.removeEventListener('keydown', open);
  }, []);
  const current = query ? 'All tools' : page;
  const navButton = name => <button key={name} aria-current={current === name ? 'page' : undefined} onClick={() => navigate(name)}>{name}</button>;
  return <div className={'shell' + (sidebar ? '' : ' compact')}>
    {sidebar && <aside><div className="brand"><img width="34" alt="" src="/luma.svg"/>Latilume</div>
      <nav aria-label="Tools">{navButton('All tools')}{Object.entries(groups).map(([group,names]) =>
        names.some(n => available.has(n)) && <section key={group}><small>{group}</small>{names.filter(n => available.has(n)).map(navButton)}</section>)}</nav>
    </aside>}
    <div className="content"><header className="topbar"><button aria-label="Toggle navigation" aria-expanded={sidebar} onClick={() => setSidebar(!sidebar)}>☰</button>
      <input id="tool-search" type="search" aria-label="Search tools" placeholder="Search tools  ·  Ctrl+K" value={query} onChange={e => setQuery(e.target.value)} onKeyDown={e => {
        if(e.key==='Escape') setQuery('');
        if(e.key==='Enter'){
          const match=[...available].find(name=>name.toLowerCase()===query.trim().toLowerCase());
          if(match) {e.preventDefault(); navigate(match);}
        }
      }}/>
      <span>{lan?.local || (lan ? 'LAN off' : 'Checking LAN…')}</span></header>
    {current === 'All tools' && <Catalog query={query} navigate={navigate} pins={pins} pin={pin}/>}
    {current === 'Resources' && <Planner close={() => navigate('Overview')}/>}
    <Devices page={current} navigate={navigate} onState={setLan}/>
    {current === 'Overview' && <main><h1>Overview</h1>
    <NetworkOverview lan={lan} name={showName && status?.name} connect={() => navigate('Devices')}/>
    <section className="cards" aria-label="Resources">
      <Resource title="Memory" reading={status?.memory} loading={loading} />
      <Resource title="Home storage" reading={status?.storage} loading={loading} />
    </section>
    <article><h2>Recent activity</h2>{activity.slice(0,3).map((entry,i) => <p key={i}>{entry.message} <small>{entry.time}</small></p>)}</article>
    <section className="shortcuts">{(pins.length ? pins : ['Devices','Files','FTP Server','Web Hosting']).map(navButton)}</section>
    <Setup lan={lan} navigate={navigate} enable={async (action,arg) => {
      const state=await invoke('devices',{action,arg});
      if(state.role!==action) throw Error(state.notice || 'LAN setup unavailable.');
      setLan(state);
    }}/>
    <footer>
      <label>
        <input type="checkbox" checked={showName}
          onChange={event => setShowName(event.target.checked)} />
        Show system name
      </label>
      <span role="status">
        {loading ? 'Checking…' : status ? 'Updated at ' + status.time : 'Readings unavailable'}
      </span>
      <button disabled={loading} onClick={() => setRevision(n => n + 1)}>
        Refresh
      </button>
    </footer>
    <button className="plan-link" title="Ctrl+I" aria-keyshortcuts="Control+i" onClick={() => navigate('Resources')}>Inventory &amp; deployment estimate →</button>
  </main>}</div></div>;
}

createRoot(document.getElementById('root')).render(<Home />);
