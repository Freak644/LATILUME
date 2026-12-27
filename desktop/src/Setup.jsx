import React, { useState } from 'react';

export default function Setup({ lan, navigate, enable }) {
  const [expanded,setExpanded]=useState(false);
  const [host,setHost]=useState(true);
  const [controller,setController]=useState(false);
  const [ip,setIp]=useState('');
  const [reviewed,setReviewed]=useState(() => localStorage.getItem('setup-reviewed')==='yes');
  const [busy,setBusy]=useState(false);
  const [message,setMessage]=useState('');
  const address=lan?.interfaces.includes(ip) ? ip : lan?.interfaces[0];
  async function start() {
    setBusy(true);
    try {
      await enable(host && controller ? 'Hybrid' : host ? 'Host' : 'Controller',address);
      localStorage.setItem('setup-reviewed','yes');
      setReviewed(true);setExpanded(false);navigate('Devices');
    } catch(error){setMessage(String(error));}
    finally {setBusy(false);}
  }
  return <article className="setup"><button className="secondary" aria-expanded={expanded} onClick={() => setExpanded(!expanded)}>
    {reviewed ? 'Review device setup' : 'Set up this device'}</button>
    {expanded && <fieldset disabled={busy}><legend>How will you use this device?</legend>
      <label><input type="checkbox" checked={host} onChange={e=>setHost(e.target.checked)}/>Set up as a host</label>
      <label><input type="checkbox" checked={controller} onChange={e=>setController(e.target.checked)}/>Use this device as a controller</label>
      {host && <p>After pairing, choose the libraries each controller can read or change under Permissions. Enable web hosting and unencrypted FTP separately. Leave Latilume running to keep approved services available.</p>}
      {controller && <p>Pair in Devices, then open Files, FTP Server or Web Hosting to use the access granted by each host.</p>}
      <label>Trusted LAN <select value={address || ''} onChange={e=>setIp(e.target.value)}>{lan?.interfaces.map(n=><option key={n}>{n}</option>)}</select></label>
      {!address && <p>Connect to a private Wi-Fi or Ethernet network to continue.</p>}
      {lan?.local ? <button onClick={()=>navigate('Settings')}>Review current LAN session</button>
        : <button disabled={!address || !(host || controller)} onClick={start}>Enable selected access</button>}
      <button className="secondary" onClick={()=>setExpanded(false)}>Skip for now</button>
      {message && <p role="alert">{message}</p>}
    </fieldset>}
  </article>;
}
