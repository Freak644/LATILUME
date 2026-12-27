import React, { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';

export default function RemoteFtp({ peer }) {
  const [report, setReport] = useState(null);
  const [message, setMessage] = useState('');
  const [busy,setBusy] = useState(false);
  async function request(op, client) {
    const result = await invoke('devices', {action:'manage_host',arg:JSON.stringify({id:peer.id,request:{op,client}})});
    if(result.error) throw Error(result.error);
    return result;
  }
  useEffect(() => {
    let current = true;
    request('status').then(result => {if(current) setReport(result);}).catch(() => {if(current) setMessage('Host unavailable. Reconnect or refresh.');});
    return () => {current=false;};
  },[peer.id,peer.address]);
  async function act(op,client) {
    setBusy(true);
    try {
      if(op==='start'){
        const reply=await invoke('devices',{action:'ftp_request',arg:peer.id});
        if(reply.error) throw Error(reply.error);
        setMessage(reply.running ? 'Already running.' : 'Requested. Approve on the host.');
        if(!report) return;
      } else setMessage('');
      setReport(await request(op==='start' ? 'status' : op,client));
    } catch(e) {setReport(null);setMessage(String(e));}
    finally {setBusy(false);}
  }
  return <article><h2>{report?.identity || 'Device '+peer.id.slice(0,12)}</h2>
    <p>{report ? (report.running ? 'Running' : 'Off') : 'Status unavailable'} · {peer.address}</p>
    <div className="row"><button disabled={busy} onClick={() => act('status')}>Refresh</button>
      {!report?.running && <button disabled={busy} onClick={() => act('start')}>Request activation</button>}
      {report?.managed && <button disabled={busy} onClick={() => act('stop')}>Stop FTP</button>}</div>
    {report?.ftp?.clients.map(c => <button key={c.id} disabled={busy} onClick={() => act('disconnect',c.id)}>Disconnect client {c.id}</button>)}
    <p role="status">{message}</p></article>;
}
