import React from 'react';

export default function NetworkOverview({lan, name, connect}) {
  return <section className="network-card" aria-label="My network">
    <div className="network-heading"><div><h2>My network</h2><p>{lan ? lan.trusted.length+' paired devices' : 'Reading devices…'}</p></div>
      <button onClick={connect}>Connect device</button></div>
    <div className="network-map"><div className="network-node"><div className="laptop-art" aria-hidden="true"><i/><b/></div>
      <h3>{name || 'This computer'}</h3><small>{lan?.local ? 'LAN enabled' : lan ? 'Local only' : 'Checking network…'}</small></div>
      {lan?.trusted.map(peer => <div className="network-node peer-node" key={peer.id}>
        <div aria-hidden="true" className="peer-art"></div><b>Device {peer.id.slice(0,8)}</b><small>Paired</small>
      </div>)}
    </div></section>;
}
