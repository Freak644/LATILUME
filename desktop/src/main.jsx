import React, { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { invoke } from '@tauri-apps/api/core';
import { describeSpace } from './space';
import './style.css';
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
  const [devices, setDevices] = useState(false);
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

  if (devices) return <Devices onClose={() => setDevices(false)} />;

  return <main>
    <header>
      <img width="46" height="46" alt="" src="/luma.svg" />
      Latilume
      <button onClick={() => setDevices(true)}>Devices</button>
    </header>
    <section className="identity">
      <strong>Local only</strong>
      <h1>{showName && status?.name || 'This computer'}</h1>
      <p>Nothing is shared with other devices.</p>
    </section>
    <section className="cards" aria-label="Resources">
      <Resource title="Memory" reading={status?.memory} loading={loading} />
      <Resource title="Home storage" reading={status?.storage} loading={loading} />
    </section>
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
  </main>;
}

createRoot(document.getElementById('root')).render(<Home />);
