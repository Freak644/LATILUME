import React, { useState } from 'react';

export const groups = {
  Workspace: ['Overview', 'Devices'],
  Storage: ['Files', 'Transfers', 'FTP Server'],
  Compute: ['Web Hosting', 'Deploy App', 'Terminal', 'Resources', 'Compute Pool'],
  Remote: ['Remote Desktop', 'Screen Mirror', 'Keyboard & Mouse', 'Second Display', 'Unlock'],
  Media: ['Camera & Mic', 'Audio'],
  System: ['Automation', 'Backups', 'Activity Logs', 'Permissions', 'Settings'],
};
export const available = new Set(['Overview','Devices','Files','Transfers','FTP Server','Web Hosting','Resources','Permissions','Settings','All tools']);

export function Catalog({ query, navigate, pins, pin }) {
  const [filter, setFilter] = useState('');
  const term = (query || filter).trim().toLowerCase();
  const sections = Object.entries(groups).map(([group, names]) =>
    [group, names.filter(name => name.toLowerCase().includes(term))]).filter(([, names]) => names.length);
  return <main><h1>All tools</h1>{!query && <input type="search" aria-label="Filter tools" placeholder="Filter tools" value={filter} onChange={e => setFilter(e.target.value)} />}
    {!sections.length && <p>No matching tools.</p>}
    {sections.map(([group,names]) => <section key={group}><h2>{group}</h2><div className="tool-grid">{names.map(name =>
      <article key={name}>{available.has(name) ? <><button onClick={() => navigate(name)}>{name}</button>
        <button className="secondary" aria-label={'Pin '+name} aria-pressed={pins.includes(name)} onClick={() => pin(name)}>{pins.includes(name) ? 'Unpin' : 'Pin'}</button></>
        : <><b>{name}</b><small>Planned</small></>}</article>)}</div></section>)}</main>;
}
