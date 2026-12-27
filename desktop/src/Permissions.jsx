import React, { useState } from 'react';

export default function Permissions({ peer, data, run }) {
  const [read, setRead] = useState(peer.policy?.read || []);
  const [write, setWrite] = useState(peer.policy?.write || false);
  const [remove, setRemove] = useState(peer.policy?.delete || false);
  const [remember, setRemember] = useState(peer.policy?.remember || false);
  const [auto,setAuto]=useState(peer.policy?.auto || false);
  const [ftp,setFtp]=useState(peer.policy?.ftp || []);
  const [ftpWrite,setFtpWrite]=useState(peer.policy?.ftpWrite || false);
  const [site,setSite]=useState(peer.policy?.site || false);
  const [excluded,setExcluded]=useState((peer.policy?.excluded || []).join(', '));
  return <details><summary>Approved libraries</summary><fieldset><legend>Libraries visible to this controller</legend>
    {data.volumes.map(v => <label key={v.id}><input type="checkbox" checked={read.includes(v.id)}
      onChange={e => setRead(e.target.checked ? [...read,v.id] : read.filter(id => id !== v.id))}/>{v.label}</label>)}
    {!data.volumes.length && <p>No user libraries available.</p>}
    <label><input type="checkbox" checked={write} onChange={e => setWrite(e.target.checked)}/>Allow file changes</label>
    <label><input type="checkbox" disabled={!write} checked={write && remove} onChange={e => setRemove(e.target.checked)}/>Allow deletion</label>
    <label><input type="checkbox" checked={site} onChange={e=>setSite(e.target.checked)}/>Allow this controller to host a static web page on the LAN</label>
    <fieldset><legend>FTP exports for this controller</legend>
      <p>Each activation requires local approval. FTP exposes credentials and contents on the LAN.</p>
      {data.volumes.map(v=><label key={v.id}><input type="checkbox" checked={ftp.includes(v.id)} onChange={e=>setFtp(e.target.checked ? [...ftp,v.id] : ftp.filter(id=>id!==v.id))}/>{v.label}</label>)}
      <label><input type="checkbox" disabled={!ftp.length} checked={ftpWrite && !!ftp.length} onChange={e=>setFtpWrite(e.target.checked)}/>Allow FTP changes and deletion</label>
    </fieldset>
    <label>Exclude names (comma separated)<input type="text" value={excluded} onChange={e => setExcluded(e.target.value)}/></label>
    <label><input type="checkbox" disabled={!data.canRemember} checked={remember && data.canRemember} onChange={e => setRemember(e.target.checked)}/>{data.canRemember ? 'Remember for this controller on '+data.local : 'Session only · network identity unavailable'}</label>
    <label><input type="checkbox" checked={auto && remember && data.canRemember} disabled={!remember || !data.canRemember}
      onChange={e=>setAuto(e.target.checked)}/>Automatically resume these grants when Latilume opens on this trusted network</label>
    <button disabled={!read.length && !site && !ftp.length} onClick={() => run('approve_access',JSON.stringify({id:peer.id,network:data.scope,site,ftp,ftpWrite:ftpWrite && !!ftp.length,auto:auto && remember && data.canRemember,excluded:excluded.split(',').map(s=>s.trim()).filter(Boolean),read,write,delete:write && remove,remember:remember && data.canRemember}))}>Apply access</button>
    <button className="secondary" onClick={() => run('revoke_access',peer.id)}>Revoke these permissions</button>
  </fieldset></details>;
}
