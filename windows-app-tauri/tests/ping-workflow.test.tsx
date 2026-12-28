import React from 'react'
import assert from 'node:assert/strict'
import { create, act } from 'react-test-renderer'
import App from '../src/App'
import { VpnProvider, useVpn } from '../src/context/VpnContext'
import HomeScreen from '../src/screens/HomeScreen'
import SettingsScreen from '../src/screens/SettingsScreen'
import { ThemeProvider } from '../src/context/ThemeContext'
import { UpdateProvider } from '../src/context/UpdateContext'
import UpdateButton from '../src/components/UpdateButton'
import { parseShareLink, parseSubscriptionData, generateShareLink, parseImportPayload, parseWireGuardConf } from '../src/utils/linkParser'
import { encodeQrMatrix, encodeQrSvgPath } from '../src/utils/qrCode'
import { encryptSvpnBackup, decryptSvpnBackup } from '../src/utils/svpnBackup'
import { pingTone, sortProfilesByPing } from '../src/utils/profilePresentation'
import { detectCountryCode, stripFlagEmojis } from '../src/utils/flags'
import { effectiveXhttpMode, withEffectiveXhttpMode } from '../src/types'
const storage = new Map<string,string>()
Object.assign(globalThis, {
 localStorage: {getItem:(k:string)=>storage.get(k)??null,setItem:(k:string,v:string)=>storage.set(k,v),removeItem:(k:string)=>storage.delete(k)},
 document:{documentElement:{lang:'en',dir:'ltr',setAttribute(){}},activeElement:null,addEventListener(){},removeEventListener(){}},
 window:{addEventListener(){},removeEventListener(){},dispatchEvent(){},setInterval,clearInterval},
})
const profile = (id:string,sub:string) => ({id,name:id,subscriptionId:sub,protocol:'vless',serverAddress:'example.com',port:443,singboxConfig:{transport:'ws',security:'tls'}})
const fixtures = [profile('gozar-1','gozar'),profile('gozar-2','gozar'),profile('sale-1','sale')]
storage.set('vpn-storage-version','1.0.6'); storage.set('vpn-profiles',JSON.stringify(fixtures));
storage.set('vpn-subscriptions',JSON.stringify([{id:'gozar',name:'GozarVPN',url:'https://example.com/a'},{id:'sale',name:'Sale',url:'https://example.com/b'}]))
storage.set('vpn-last-screen','profiles');storage.set('vpn-selected-subscription','gozar')
let context:any, pingListener:any, vpnListener:any, failoverTriggerListener:any, calls:any[]=[]
let pending:((result:any)=>void)[]=[]
let latencyPending:((result:any)=>void)[]=[]
const api={onVpnStateChanged:(fn:any)=>{vpnListener=fn;return ()=>{if(vpnListener===fn)vpnListener=()=>{}}},onFailoverTriggered:(fn:any)=>{failoverTriggerListener=fn;return ()=>{if(failoverTriggerListener===fn)failoverTriggerListener=null}},onVpnLog(){},onTrayConnect(){},onTrayDisconnect(){},onPingResult:(fn:any)=>pingListener=fn,
 batchRealDelay:(profiles:any[],url:any,requestId:string)=>{calls.push({ids:profiles.map(p=>p.id),requestId});return new Promise(resolve=>pending.push(resolve))},
 cancelPingTests:async()=>{},testLatency:()=>new Promise(resolve=>latencyPending.push(resolve)),fetchOriginalIp:async()=>'5.123.45.67',
 tcpPing:async()=>({success:true,latency:41}),httpPing:async()=>({success:true,latency:42})}
;(window as any).electronAPI=api
const flush=async(fn?:()=>any)=>{await act(async()=>{await fn?.();await Promise.resolve()})}
function text(node:any):string {return Array.isArray(node)?node.map(text).join(''):typeof node==='object'&&node?text(node.children):String(node??'')}
function button(tree:any,label:string) {return tree.root.findAllByType('button').find((b:any)=>text(b.children).trim()===label)!}
function chip(tree:any,label:string) {return tree.root.findAllByType('div').find((b:any)=>b.props.className?.includes('profile-card') && text(b.children).trim()===label)!}
async function run(){
 const echLink='vless://00000000-0000-0000-0000-000000000001@example.com:443?security=tls&type=xhttp&mode=packet-up&ech=cloudflare-ech.com%2Budp%3A%2F%2F1.1.1.1&path=%2Ftest%252Fkeep#Finland';
 const ech=parseShareLink(echLink)!;assert.equal(ech.config.ech,'cloudflare-ech.com+udp://1.1.1.1');assert.equal(ech.config.path,'/test%2Fkeep');
 assert.deepEqual(parseShareLink(generateShareLink('vless',ech.name,ech.config)),ech);
 assert.equal(parseSubscriptionData(echLink,{},'https://example.com/sub').links.length,1);
 const xhttp=(mode?:string,xhttpModeOverride?:string)=>({...fixtures[0],xhttpModeOverride,singboxConfig:{transport:'xhttp',security:'tls',mode}}) as any;
 assert.equal(effectiveXhttpMode(xhttp('auto'),true),'stream-up','Auto links use stream-up by default');
 assert.equal(effectiveXhttpMode(xhttp(undefined),false),'auto');
 assert.equal(effectiveXhttpMode(xhttp('packet-up'),true),'packet-up','An explicit server mode is respected');
 assert.equal(effectiveXhttpMode(xhttp('stream-up','packet-up'),true),'packet-up','A profile choice wins');
 assert.equal(effectiveXhttpMode(fixtures[0] as any,true),undefined);
 assert.equal(withEffectiveXhttpMode(xhttp('auto'),true).singboxConfig?.mode,'stream-up');
 const gecko=parseShareLink('hysteria2://p%3A%40ss@example.com:443?obfs=gecko&obfs-password=test&minPacketSize=600&maxPacketSize=1300#Test')!;
 assert.equal(gecko.config.uuid,'p:@ss');assert.equal(gecko.config.hysteriaObfsMinPacketSize,600);
 assert.deepEqual(parseShareLink(generateShareLink('hysteria2',gecko.name,gecko.config)),gecko);
 // Phase 1 protocols: hy2:// (+ mport, pinSHA256), tuic://, anytls://, wireguard://, .conf, sing-box JSON, Clash YAML
 const hy2 = parseShareLink('hy2://user:pass@hy.example.com:443?mport=2000-3000&sni=hy.example.com&obfs=salamander&obfs-password=obfs1&pinSHA256=sha256%2F47DEQpj8HBSa%2B%2FTImW%2B5JCeuQeRkm5NMpJWZG3hSuFU%3D&insecure=1#HY2-DE')!;
 assert.equal(hy2.protocol, 'hysteria2');
 assert.equal(hy2.config.uuid, 'user:pass');
 assert.equal(hy2.config.hysteriaMport, '2000-3000');
 assert.equal(hy2.config.hysteriaPinSha256, 'sha256/47DEQpj8HBSa+/TImW+5JCeuQeRkm5NMpJWZG3hSuFU=');
 assert.deepEqual(parseShareLink(generateShareLink('hysteria2', hy2.name, hy2.config)), hy2);

 const tuic = parseShareLink('tuic://00000000-0000-4000-8000-000000000010:tuicpw@tuic.example.com:8443?congestion_control=bbr&udp_relay_mode=native&alpn=h3&sni=tuic.example.com&zero_rtt_handshake=1&heartbeat=10s&allow_insecure=1#TUIC-NL')!;
 assert.equal(tuic.protocol, 'tuic');
 assert.equal(tuic.config.tuicPassword, 'tuicpw');
 assert.equal(tuic.config.congestionControl, 'bbr');
 assert.equal(tuic.config.zeroRttHandshake, true);
 assert.equal(tuic.config.heartbeat, '10s');
 assert.deepEqual(parseShareLink(generateShareLink('tuic', tuic.name, tuic.config)), tuic);

 const anytls = parseShareLink('anytls://anypw@any.example.com:443?sni=any.example.com&fp=chrome&alpn=h2,http/1.1&idle_session_check_interval=30s&idle_session_timeout=45s&min_idle_session=2#AnyTLS-FR')!;
 assert.equal(anytls.protocol, 'anytls');
 assert.equal(anytls.config.uuid, 'anypw');
 assert.equal(anytls.config.idleSessionTimeout, '45s');
 assert.equal(anytls.config.minIdleSession, 2);
 assert.deepEqual(parseShareLink(generateShareLink('anytls', anytls.name, anytls.config)), anytls);

 const wgUri = parseShareLink('wg://gA8Q2sL9zT4nV7bC1xE6rM0wK5jH3pF8yD2uN4vB9mQ%3D@162.159.192.1:2408?publickey=bF3kM9pW2xL7vN4qT8rH1cJ5yD6sA0eG3uZ8wB2nK4Y%3D&address=172.16.0.2/32,2606:4700::2/128&mtu=1280&reserved=12,34,56&keepalive=25#WARP-1')!;
 assert.equal(wgUri.protocol, 'wireguard');
 assert.deepEqual(wgUri.config.wgReserved, [12, 34, 56]);
 assert.equal(wgUri.config.wgMtu, 1280);
 assert.equal(wgUri.config.wgKeepalive, 25);
 assert.deepEqual(parseShareLink(generateShareLink('wireguard', wgUri.name, wgUri.config)), wgUri);

 const wgConf = parseWireGuardConf(`[Interface]
PrivateKey = gA8Q2sL9zT4nV7bC1xE6rM0wK5jH3pF8yD2uN4vB9mQ=
Address = 172.16.0.2/32, 2606:4700:110::2/128
MTU = 1280
# reserved = 10, 20, 30
[Peer]
PublicKey = bF3kM9pW2xL7vN4qT8rH1cJ5yD6sA0eG3uZ8wB2nK4Y=
Endpoint = 162.159.192.1:2408
PersistentKeepalive = 25`, 'MyWARP')!;
 assert.equal(wgConf.name, 'MyWARP');
 assert.equal(wgConf.protocol, 'wireguard');
 assert.deepEqual(wgConf.config.wgReserved, [10, 20, 30]);
 assert.equal(wgConf.config.port, 2408);

 const sbSubJson = JSON.stringify({
  endpoints: [{ type: 'wireguard', tag: 'WG-SB', private_key: 'privK=', address: ['172.16.0.2/32'], mtu: 1280, peers: [{ address: '162.159.192.1', port: 2408, public_key: 'pubK=', reserved: [1, 2, 3] }] }],
  outbounds: [
   { type: 'direct', tag: 'direct' },
   { type: 'tuic', tag: 'TUIC-SB', server: '192.0.2.20', server_port: 8443, uuid: 'u1', password: 'p1', congestion_control: 'bbr', tls: { enabled: true, server_name: 't.example.com', alpn: ['h3'] } },
   { type: 'anytls', tag: 'ANY-SB', server: '192.0.2.21', server_port: 443, password: 'ap', tls: { enabled: true, server_name: 'a.example.com' } }
  ]
 });
 const sbParsed = parseSubscriptionData(sbSubJson, {}, 'https://sub.example.com/sb').links;
 assert.deepEqual(sbParsed.map(x => `${x.protocol}:${x.name}`), ['wireguard:WG-SB', 'tuic:TUIC-SB', 'anytls:ANY-SB']);

 const clashYaml = `proxies:
  - { name: "Flow-VLESS", type: vless, server: 192.0.2.30, port: 443, uuid: "00000000-0000-4000-8000-000000000099", tls: true, servername: v.example.com, network: ws, ws-opts: { path: /ws, headers: { Host: v.example.com } } }
  - name: "Block-HY2"
    type: hysteria2
    server: 192.0.2.31
    port: 443
    ports: 2000-3000
    password: secret
    sni: hy.example.com
    skip-cert-verify: true
  - name: "Block-WG"
    type: wireguard
    server: 162.159.192.1
    port: 2408
    ip: 172.16.0.2
    private-key: privK=
    public-key: pubK=
    reserved: [7, 8, 9]
proxy-groups:
  - name: Auto
    type: url-test
`;
 const clashParsed = parseSubscriptionData(clashYaml, {}, 'https://sub.example.com/clash.yaml').links;
 assert.deepEqual(clashParsed.map(x => `${x.protocol}:${x.name}`), ['vless:Flow-VLESS', 'hysteria2:Block-HY2', 'wireguard:Block-WG']);
 assert.equal(clashParsed[1].config.hysteriaMport, '2000-3000');
 assert.deepEqual(clashParsed[2].config.wgReserved, [7, 8, 9]);
 assert.equal(parseImportPayload(btoa(`${generateShareLink('tuic', tuic.name, tuic.config)}\n${generateShareLink('anytls', anytls.name, anytls.config)}`)).length, 2, 'Base64 multi-protocol URI list parses');
 const unicodeName = 'سرور آزمایشی 🇩🇪';
 const vmess = generateShareLink('vmess', unicodeName, { uuid: 'synthetic-id', address: 'example.com', port: 443, transport: 'tcp', security: 'tls' });
 assert.equal(parseShareLink(vmess)?.name, unicodeName);
 const thresholds = [undefined, -1, 0, 99, 100, 160, 161, 270, 271];
 assert.deepEqual(thresholds.map(pingTone), ['untested', 'red', 'blue', 'blue', 'green', 'green', 'yellow', 'yellow', 'red']);
 const ranked = [
  { ...fixtures[0], id:'untested', ping:undefined }, { ...fixtures[0], id:'slow', ping:400 },
  { ...fixtures[0], id:'timeout', ping:-1 }, { ...fixtures[0], id:'fast', ping:20 },
  { ...fixtures[0], id:'fast-tie', ping:20 }, { ...fixtures[0], id:'invalid', ping:NaN }
 ] as Parameters<typeof sortProfilesByPing>[0];
 assert.deepEqual(sortProfilesByPing(ranked).map(p=>p.id), ['fast', 'fast-tie', 'slow', 'untested', 'timeout', 'invalid']);
 assert.equal(ranked[0].id, 'untested', 'Sorting cannot change the stored order');
 let app:any;await flush(()=>{app=create(<App/>)});
 assert.ok(chip(app,'GozarVPN').props.className.includes('selected'))
 await act(()=>{button(app,'Test all').props.onClick()}); assert.deepEqual(calls[0].ids,['gozar-1','gozar-2'])
 await flush(()=>button(app,'Stop').props.onClick());
 await flush(()=>{pingListener({profileId:'gozar-1',latency:999,mode:'real',requestId:calls[0].requestId});pending.shift()!({'gozar-1':999})});
 assert.ok(!text(app.toJSON()).includes('999ms'))
 const sort = () => app.root.findAllByType('select').find((s:any)=>s.props.value === 'default' || s.props.value === 'ping');
 const order = () => app.root.findAllByType('button')
  .filter((r:any)=>r.props.className === 'config-card-select').map((r:any)=>r.props['aria-label']);
 assert.deepEqual(order(), ['Select gozar-1','Select gozar-2']);
 const storedOrder=JSON.stringify(JSON.parse(storage.get('vpn-profiles')!).map((p:any)=>p.id));
 await flush(()=>sort().props.onChange({target:{value:'ping'}}));
 assert.equal(storage.get('vpn-profile-sort'),'ping');
 const target=()=>app.root.findByProps({'aria-label':'Select gozar-2'});
 const actionBar=()=>app.root.findAllByProps({'aria-label':'Profile actions'});
 assert.equal(actionBar().length,0);
 const trigger={ scrollIntoView(){}, focus(){} };
 await flush(()=>target().props.onKeyDown({key:'F10',shiftKey:true,preventDefault(){},currentTarget:trigger}));
 assert.ok(text(actionBar()[0].children).includes('gozar-2'));
 assert.equal(storage.get('vpn-selected-profile'),undefined,'Actions must not select a connection');
 await flush(()=>button(app,'Edit').props.onClick());
 assert.ok(text(app.toJSON()).includes('Edit Profile'));
 assert.ok(app.root.findAllByType('input').some((i:any)=>i.props.value==='gozar-2'));
 await flush(()=>button(app,'Cancel').props.onClick());
 await flush(()=>target().props.onContextMenu({button:2,preventDefault(){},currentTarget:trigger}));
 let confirmed='';
 Object.assign(globalThis,{confirm:(message:string)=>{confirmed=message;return false}});
 await flush(()=>button(app,'Delete').props.onClick());
 assert.ok(confirmed.includes('gozar-2'));
 assert.deepEqual(order(), ['Select gozar-1','Select gozar-2']);
 await flush(()=>chip(app,'Sale').props.onClick());
 assert.deepEqual(order(), ['Select sale-1']);
 assert.equal(actionBar().length,0);
 await flush(()=>chip(app,'GozarVPN').props.onClick());
 assert.equal(JSON.stringify(JSON.parse(storage.get('vpn-profiles')!).map((p:any)=>p.id)),storedOrder);
 await flush(()=>button(app,'Connection').props.onClick());await flush(()=>button(app,'Profiles').props.onClick());
 assert.equal(sort().props.value,'ping','Sort survives leaving the profiles tab');
 assert.ok(chip(app,'GozarVPN').props.className.includes('selected'))
 await flush(()=>app.unmount());await flush(()=>{app=create(<App/>)});
 assert.ok(button(app,'Profiles').props.className.includes('active'));assert.ok(chip(app,'GozarVPN').props.className.includes('selected'));
 assert.equal(sort().props.value,'ping','Sort is restored on restart');
 await flush(()=>app.unmount());
 function Capture(){context=useVpn();return null}
 let tree:any;await flush(()=>{tree=create(<VpnProvider><Capture/><HomeScreen/></VpnProvider>)});
 await flush(()=>context.selectProfile(fixtures[2]));assert.equal(storage.get('vpn-selected-profile'),'sale-1');
 await flush(()=>tree.unmount());await flush(()=>{tree=create(<VpnProvider><Capture/><HomeScreen/></VpnProvider>)});
 assert.equal(context.currentProfile?.id,'sale-1','Manual profile choice survives application restart');
 let old:any;await flush(()=>{old=context.testAllPings('real',['gozar-1']);void context.testAllPings('real',['sale-1'])});
 assert.equal(calls.length,2,'Immediate duplicate requests are rejected')
 await flush(()=>context.cancelPings());let next:any;await flush(()=>{next=context.testAllPings('real',['sale-1'])});
 await flush(()=>pending.shift()!({'gozar-1':998}));await old;
 assert.equal(context.isTestingPings,true,'Old finalization must not reset newer run')
 await flush(()=>{pingListener({profileId:'sale-1',latency:123,mode:'real',requestId:calls.at(-1).requestId});pending.shift()!({'sale-1':123})});await next;
 assert.equal(context.profiles.find((p:any)=>p.id==='sale-1').ping,123);assert.equal(context.isTestingPings,false)
 await flush(()=>vpnListener({status:'connected',profile:fixtures[0]}));assert.equal(latencyPending.length,1)
 // Switching the session while an HTTP request is pending must ignore its result.
 await flush(()=>vpnListener({status:'disconnected'}));await flush(()=>vpnListener({status:'connected',profile:fixtures[2]}));
 await flush(()=>latencyPending.shift()!({success:true,latency:997}));assert.ok(!text(tree.toJSON()).includes('997ms'))
 await flush(()=>latencyPending.shift()!({success:true,latency:88}));assert.ok(text(tree.toJSON()).includes('88ms'))
 const latencyModeSelect = tree.root.findByProps({className:'form-input form-select latency-mode-select'})
 assert.equal(latencyModeSelect.props.value,'5s','Live ping defaults to automatic 5-second polling')
 assert.equal(button(tree,'Test').props.disabled,false,'Manual Test button remains usable while on 5s auto ping')
 const liveStats={uploadSpeed:8192,downloadSpeed:65536,totalUploaded:3000000,totalDownloaded:8000000,connectedTime:125000,privateIp:'172.19.0.1',publicIp:'1.2.3.4',mtu:1400};
 await flush(()=>vpnListener({status:'connected',profile:fixtures[2],stats:liveStats}));
 const liveHomeText=text(tree.toJSON());
 assert.ok(liveHomeText.includes('2:05'));
 assert.ok(liveHomeText.includes('Session Data Usage')&&liveHomeText.includes('10.49 MB')&&liveHomeText.includes('7.63 MB')&&liveHomeText.includes('2.86 MB'),'Session Data Usage card shows Total, Downloaded, and Uploaded');
 await flush(()=>tree.update(<VpnProvider><Capture/></VpnProvider>));
 await flush(()=>vpnListener({status:'connected',profile:fixtures[2],stats:{...liveStats,connectedTime:126000,downloadSpeed:131072}}));
 await flush(()=>tree.update(<VpnProvider><Capture/><HomeScreen/></VpnProvider>));
 const remountedHomeText=text(tree.toJSON());
 assert.ok(remountedHomeText.includes('2:06'),'Tab remount uses service clock');
 assert.ok(remountedHomeText.includes('5.123.45.67'),'Original IP persists across tab remount while connected');
 assert.equal(tree.root.findAll((n:any)=>n.props?.className==='usage-ratio-bar').length,0,'Usage ratio bar is removed');
 assert.equal(context.stats.downloadSpeed,131072);
 await flush(()=>tree.unmount());
 let recovery:any;(api as any).getVpnState=()=>new Promise(resolve=>recovery=resolve);
 await flush(()=>{tree=create(<VpnProvider><Capture/></VpnProvider>)});
 await flush(()=>vpnListener({status:'connected',profile:fixtures[2],stats:liveStats}));
 await flush(()=>recovery({status:'disconnected',profile:null,stats:{...liveStats,connectedTime:0}}));
 assert.equal(context.connectionState,'connected','Older recovery response must not overwrite a newer live event');
 assert.equal(context.stats.connectedTime,125000);await flush(()=>tree.unmount());delete (api as any).getVpnState;
 (api as any).fetchSubscription=async()=>({success:true,content:'vless://00000000-0000-4000-8000-000000000001@renewed.example.com:443?security=tls&type=ws#gozar-1',headers:{}});
 await flush(()=>{tree=create(<VpnProvider><Capture/></VpnProvider>)});
 await flush(()=>context.selectProfile(context.profiles.find((p:any)=>p.id==='gozar-1')));
 await flush(()=>context.refreshSubscription('gozar'));
 assert.equal(context.currentProfile.id,'gozar-1','Subscription renewal keeps selected identity');assert.equal(context.currentProfile.serverAddress,'renewed.example.com');
 await flush(()=>tree.unmount());
 let routingCalls:any[]=[];let routingPending:((result:any)=>void)[]=[];let activeRouting=0,maxActiveRouting=0;
 (api as any).connect=(p:any)=>{
  routingCalls.push(p);activeRouting++;maxActiveRouting=Math.max(maxActiveRouting,activeRouting);
  return new Promise(resolve=>routingPending.push(result=>{activeRouting--;resolve(result)}))
 }
 await flush(()=>{tree=create(<ThemeProvider><VpnProvider><UpdateProvider><Capture/><SettingsScreen/></UpdateProvider></VpnProvider></ThemeProvider>)});
 await flush(()=>vpnListener({status:'connected',profile:fixtures[0]}));
 const dnsForm = () => tree.root.findByProps({className:'tunnel-dns-settings'});
 const dnsInput = () => tree.root.findByProps({id:'tunnel-doh-url'});
 assert.equal(dnsInput().props.value,'https://8.8.8.8/dns-query','An existing settings file gets the Google DNS default');
 await flush(()=>dnsInput().props.onChange({target:{value:'http://resolver.example.com/dns-query'}}));
 await flush(()=>dnsForm().props.onSubmit({preventDefault(){}}));
 assert.ok(tree.root.findByProps({role:'alert'}));
 await flush(()=>dnsInput().props.onChange({target:{value:'https://resolver.example.com/dns-query'}}));
 await flush(()=>dnsForm().props.onSubmit({preventDefault(){}}));
 assert.equal(context.settings.tunnelDnsUrl,'https://resolver.example.com/dns-query');
 assert.equal(routingCalls.length,0,'Saving Tunnel DNS waits for the next connection');
 const inputs=()=>tree.root.findAllByType('textarea')
 for(let i=0;i<5;i++)await flush(()=>inputs()[1].props.onBlur());
 assert.equal(routingCalls.length,0,'Unchanged blur must not reconnect')
 await flush(()=>inputs()[1].props.onChange({target:{value:'1.1.1.1\n10.50.0.0/16'}}));
 await flush(()=>inputs()[1].props.onBlur());
 await act(()=>{tree.root.findByProps({'aria-label':'Save bypass IPs'}).props.onClick()});
 assert.equal(routingCalls.length,1,'Blur followed by Save must apply once')
 await flush(()=>inputs()[0].props.onChange({target:{value:'https://example.com/a\n*.example.com'}}));
 await flush(()=>inputs()[0].props.onBlur());
 assert.equal(routingCalls.length,1,'Domain edit must queue behind an in-flight IP apply')
 await flush(()=>routingPending.shift()!({success:true}));
 assert.equal(routingCalls.length,2);assert.equal(maxActiveRouting,1);
 assert.deepEqual(routingCalls[1].bypassDomains,['example.com']);assert.deepEqual(routingCalls[1].bypassIps,['1.1.1.1','10.50.0.0/16']);
 assert.equal(routingCalls[1].tunnelDnsUrl,'https://resolver.example.com/dns-query');
 assert.equal(routingCalls[1].tunnelDnsFakeIp,false);
 await flush(()=>routingPending.shift()!({success:true}));
 for(let i=0;i<5;i++)await flush(()=>{inputs()[0].props.onBlur();inputs()[1].props.onBlur()});
 assert.equal(routingCalls.length,2,'Neither input may restart repeatedly after save')
 ;(document as any).hasFocus=()=>false;
 await flush(()=>inputs()[1].props.onChange({target:{value:'192.168.10.5'}}));await flush(()=>inputs()[1].props.onBlur());
 assert.equal(routingCalls.length,2,'Losing application focus must not apply a partial edit')
 ;(document as any).hasFocus=()=>true;
 await act(()=>{tree.root.findByProps({'aria-label':'Save bypass IPs'}).props.onClick()});
 assert.equal(routingCalls.length,3);await flush(()=>routingPending.shift()!({success:true}));
 const saved=JSON.parse(storage.get('vpn-settings')!);assert.deepEqual(saved.bypassIps,['192.168.10.5']);assert.deepEqual(saved.bypassDomains,['example.com']);
 assert.equal(saved.tunnelDnsUrl,'https://resolver.example.com/dns-query');
 await flush(()=>button(tree,'Use Google DNS').props.onClick());
 assert.equal(JSON.parse(storage.get('vpn-settings')!).tunnelDnsUrl,'https://8.8.8.8/dns-query');
 await flush(()=>tree.unmount());
 let checks=0,installs=0,externalOpens=0;let updatePending:((result:any)=>void)[]=[];
 ;(api as any).checkUpdate=()=>{checks++;return new Promise(resolve=>updatePending.push(resolve))};
 ;(api as any).installUpdate=async()=>{installs++};(api as any).openExternal=()=>{externalOpens++};
 await flush(()=>{tree=create(<UpdateProvider><UpdateButton compact/></UpdateProvider>)});
 assert.equal(checks,1);assert.equal(button(tree,'Checking…').props.disabled,true);
 await flush(()=>updatePending.shift()!(null));assert.ok(text(tree.toJSON()).includes('Up to date'));
 await flush(()=>button(tree,'Check for Updates').props.onClick());assert.equal(checks,2);
 await flush(()=>updatePending.shift()!({version:'2.0.38'}));assert.ok(button(tree,'Update v2.0.38'));
 assert.equal(externalOpens,0,'Sidebar manual check must call updater instead of opening releases');
 assert.equal(installs,0,'Checking must not install automatically');
 await flush(()=>button(tree,'Update v2.0.38').props.onClick());assert.equal(installs,1);
 await flush(()=>tree.unmount());
 // Sidebar quick-connect button & VPN/Proxy mode switcher stay synced with HomeScreen.
 let sidebarConnectCalls = 0, sidebarDisconnectCalls = 0;
 let connectedPayloads: any[] = [];
 (api as any).connect = async (p: any) => { sidebarConnectCalls++; connectedPayloads.push(p); return { success: true }; };
 (api as any).disconnect = async () => { sidebarDisconnectCalls++; return { success: true }; };
 storage.set('vpn-last-screen', 'profiles');
 storage.set('vpn-selected-profile', 'gozar-1');
 await flush(() => { app = create(<App />); });
 const sidebarBtn = () => app.root.findAllByType('button').find((b: any) => b.props.className?.includes('sidebar-connect-card'))!;
 assert.ok(sidebarBtn(), 'Sidebar quick-connect button is rendered on Profiles screen');
 assert.equal(sidebarBtn().props['aria-pressed'], false);
 assert.ok(text(sidebarBtn().children).includes('Connect'));
 assert.ok(text(sidebarBtn().children).includes('gozar-1'));
 const modeButtons = (label: string) => app.root.findAllByType('button').filter((b: any) => b.props.className?.includes('mode-switcher-btn') && text(b.children).trim() === label);
 assert.equal(modeButtons('VPN')[0].props['aria-pressed'], true, 'Connection mode defaults to VPN');
 assert.equal(modeButtons('Proxy')[0].props['aria-pressed'], false);
 await flush(() => modeButtons('Proxy')[0].props.onClick());
 assert.equal(modeButtons('Proxy')[0].props['aria-pressed'], true, 'Selecting Proxy updates sidebar mode switcher');
 assert.equal(JSON.parse(storage.get('vpn-settings')!).connectionMode, 'proxy', 'Proxy mode persists in settings');
 await flush(() => sidebarBtn().props.onClick());
 assert.equal(sidebarConnectCalls, 1);
 assert.equal(connectedPayloads[0].connectionMode, 'proxy', 'Connecting in Proxy mode sends connectionMode=proxy');
 assert.equal(sidebarBtn().props['aria-pressed'], true);
 assert.ok(sidebarBtn().props.className.includes('connected'));
 assert.ok(text(sidebarBtn().children).includes('Connected'));
 await flush(() => button(app, 'Connection').props.onClick());
 assert.equal(modeButtons('Proxy').length, 2, 'Both sidebar and HomeScreen render synced mode switcher');
 assert.ok(modeButtons('Proxy').every((b: any) => b.props['aria-pressed'] === true), 'HomeScreen switcher stays synced with sidebar');
 // Mode switching MUST be locked while connected — only allowed after disconnecting.
 assert.ok(modeButtons('VPN').every((b: any) => b.props.disabled === true), 'VPN buttons are disabled while connected');
 assert.ok(modeButtons('Proxy').every((b: any) => b.props.disabled === true), 'Proxy buttons are disabled while connected');
 await flush(() => modeButtons('VPN')[1].props.onClick());
 assert.equal(sidebarConnectCalls, 1, 'Clicking mode button while connected must not switch or reconnect');
 assert.equal(JSON.parse(storage.get('vpn-settings')!).connectionMode, 'proxy', 'Mode remains locked to proxy while connected');
 const homeBtn = () => app.root.findAllByType('button').find((b: any) => b.props.className?.includes('connection-button'))!;
 assert.ok(homeBtn().props.className.includes('connect-slider'), 'Home connect button uses sliding pill toggle');
 assert.ok(homeBtn().props.className.includes('connected'));
 assert.equal(homeBtn().props['aria-pressed'], true);
 assert.equal(app.root.findAll((n: any) => n.props?.className === 'connect-slider-thumb').length, 1, 'Sliding thumb is rendered');
 assert.ok(app.root.findAll((n: any) => n.props?.className === 'connect-sparkle').length >= 5, 'Connected comet sparkles are rendered');
 await flush(() => homeBtn().props.onClick());
 assert.equal(sidebarDisconnectCalls, 1);
 assert.equal(sidebarBtn().props['aria-pressed'], false);
 assert.ok(sidebarBtn().props.className.includes('disconnected'));
 assert.equal(app.root.findAll((n: any) => n.props?.className === 'connect-sparkle').length, 0, 'Comet sparkles clear when disconnected');
 // Once disconnected, switching back to VPN is enabled again.
 assert.ok(modeButtons('VPN').every((b: any) => b.props.disabled === false), 'Mode switcher unlocks once disconnected');
 await flush(() => modeButtons('VPN')[1].props.onClick());
 assert.ok(modeButtons('VPN').every((b: any) => b.props['aria-pressed'] === true), 'Switching back to VPN works when disconnected');
 assert.equal(JSON.parse(storage.get('vpn-settings')!).connectionMode, 'vpn');
 await flush(() => app.unmount());
 // Smart country parser + emoji stripping + circular flag rendering.
 assert.equal(detectCountryCode('🇩🇪 DE2'), 'DE');
 assert.equal(detectCountryCode('DE2'), 'DE');
 assert.equal(detectCountryCode('FR2'), 'FR');
 assert.equal(detectCountryCode('NL2'), 'NL');
 assert.equal(detectCountryCode('Frankfurt am Main, Hesse, DE | MohammadReza'), 'DE');
 assert.equal(detectCountryCode('United-Kingdom'), 'GB');
 assert.equal(detectCountryCode('🇬🇧 UK-1'), 'GB');
 assert.equal(detectCountryCode('سرور آلمان'), 'DE');
 assert.equal(detectCountryCode('custom-node', undefined, 'nl.rahanetmci.com'), 'NL');
 assert.equal(detectCountryCode('gozar-1', undefined, 'example.com'), '');
 assert.equal(stripFlagEmojis('🇩🇪 DE2'), 'DE2');
 assert.equal(stripFlagEmojis('🇳🇱 Netherlands'), 'Netherlands');
 const flaggedProfiles = [
  { ...fixtures[0], id: 'de2', name: '🇩🇪 DE2', serverAddress: '104.16.0.1' },
  { ...fixtures[1], id: 'nl2', name: '🇳🇱 NL2', serverAddress: '172.67.199.247' },
 ];
 delete (api as any).fetchSubscription;
 storage.set('vpn-profiles', JSON.stringify(flaggedProfiles));
 storage.set('vpn-selected-profile', 'de2');
 storage.set('vpn-last-screen', 'profiles');
 await flush(() => { app = create(<App />); });
 const flagCircles = app.root.findAll((n: any) => n.props?.className?.includes('country-flag-circle'));
 assert.ok(flagCircles.some((n: any) => n.props['data-country-code'] === 'DE'), 'Selected DE2 card keeps its circular German flag');
 assert.ok(flagCircles.some((n: any) => n.props['data-country-code'] === 'NL'), 'NL2 card renders circular Dutch flag');
 assert.equal(app.root.findAll((n: any) => n.props?.className === 'config-card-selected-badge').length, 1, 'Selected card shows corner check badge over circular flag');
 const de2CardName = app.root.findAll((n: any) => n.props?.className === 'config-card-name').map((n: any) => text(n.children));
 assert.ok(de2CardName.includes('DE2') && !de2CardName.some((n: string) => n.includes('🇩🇪')), 'Redundant flag emoji is stripped next to circular SVG flag');
 await flush(() => app.unmount());
 storage.set('vpn-profiles', JSON.stringify(fixtures));
 storage.set('vpn-selected-profile', 'gozar-1');
 // Independent Core Updates workflow: auto-check detects update, sidebar shows badge, manual check & install update version cleanly.
 let coreCheckCalls = 0, coreInstallCalls: string[] = [];
 let coreProgressCb: ((p: any) => void) | null = null;
 let coreInstallPending: ((res: any) => void)[] = [];
 (api as any).getCoreVersions = async () => ({ singbox: '1.14.9-lx.55', xray: '26.11.9' });
 (api as any).checkCoreUpdates = async () => {
  coreCheckCalls++;
  return {
   singbox: { core: 'singbox', currentVersion: '1.14.9-lx.55', latestVersion: '1.14.10-lx.59', updateAvailable: true, assetSize: 30481537, error: null },
   xray: { core: 'xray', currentVersion: '26.11.9', latestVersion: '26.11.9', updateAvailable: false, assetSize: 16697596, error: null },
   checkedAt: Date.now()
  };
 };
 (api as any).onCoreUpdateProgress = async (cb: any) => { coreProgressCb = cb; return () => { coreProgressCb = null; }; };
 (api as any).installCoreUpdate = (core: string) => {
  coreInstallCalls.push(core);
  return new Promise(resolve => coreInstallPending.push(resolve));
 };
 await flush(() => { app = create(<App />); });
 assert.ok(coreCheckCalls >= 1, 'Core updates auto-check runs on startup');
 assert.equal(app.root.findAllByProps({ 'aria-label': 'Core update available' }).length, 1, 'Sidebar shows core update dot on Settings');
 await flush(() => button(app, 'Settings').props.onClick());
 assert.equal(app.root.findAllByProps({ 'aria-label': 'Core Updates' }).length, 1, 'Core Updates panel must render exactly once');
 const settingsText = text(app.toJSON());
 assert.ok(settingsText.includes('Core Updates'));
 assert.ok(settingsText.includes('Update to 1.14.10-lx.59'));
 assert.ok(settingsText.includes('Up to date'));
 assert.ok(!settingsText.includes('Restore bundled'), 'No rollback UI should be shown');
 await flush(() => button(app, 'Check Core Updates').props.onClick());
 assert.ok(coreCheckCalls >= 2, 'Manual Check Core Updates button triggers check');
 await act(() => { button(app, 'Update to 1.14.10-lx.59').props.onClick(); });
 assert.deepEqual(coreInstallCalls, ['singbox']);
 await flush(() => coreProgressCb?.({ core: 'singbox', downloaded: 15000000, total: 30000000, phase: 'downloading' }));
 assert.ok(text(app.toJSON()).includes('Downloading 50%'));
 (api as any).getCoreVersions = async () => ({ singbox: '1.14.10-lx.59', xray: '26.11.9' });
 await flush(() => coreInstallPending.shift()!({ core: 'singbox', version: '1.14.10-lx.59', disconnectedVpn: false }));
 const afterCoreUpdate = text(app.toJSON());
 assert.ok(afterCoreUpdate.includes('sing-box updated to 1.14.10-lx.59.'));
 assert.ok(afterCoreUpdate.includes('1.14.10-lx.59'));
 assert.equal(app.root.findAllByProps({ 'aria-label': 'Core update available' }).length, 0, 'Core update badge clears once installed');
 await flush(() => app.unmount());
 // Iran Routing Rules panel: renders once, detects upstream update, downloads with progress, and installs cleanly.
 let rulesCheckCalls = 0, rulesInstallCalls = 0;
 let rulesProgressCb: ((p: any) => void) | null = null;
 let rulesInstallPending: ((res: any) => void)[] = [];
 (api as any).getRulesStatus = async () => ({
  currentVersion: '202612231152', currentUpdatedAt: '2026-12-23T11:52:29Z',
  latestVersion: null, latestUpdatedAt: null, updateAvailable: false,
  rulesCount: 12, source: 'chocolate4u/Iran-sing-box-rules', usingUpdatedRules: false, error: null, checkedAt: Date.now()
 });
 (api as any).checkRulesUpdates = async () => {
  rulesCheckCalls++;
  return {
   currentVersion: '202612231152', currentUpdatedAt: '2026-12-23T11:52:29Z',
   latestVersion: '202612240900', latestUpdatedAt: '2026-12-24T09:00:00Z', updateAvailable: true,
   rulesCount: 12, source: 'chocolate4u/Iran-sing-box-rules', usingUpdatedRules: false, error: null, checkedAt: Date.now()
  };
 };
 (api as any).onRulesUpdateProgress = async (cb: any) => { rulesProgressCb = cb; return () => { rulesProgressCb = null; }; };
 (api as any).installRulesUpdate = () => {
  rulesInstallCalls++;
  return new Promise(resolve => rulesInstallPending.push(resolve));
 };
 await flush(() => { app = create(<App />); });
 await flush(() => button(app, 'Settings').props.onClick());
 assert.equal(app.root.findAllByProps({ 'aria-label': 'Iran Routing Rules' }).length, 1, 'Iran Routing Rules panel must render exactly once');
 const orderedSettingsText = text(app.toJSON());
 assert.ok(
  orderedSettingsText.indexOf('Bypass Iranian Websites') >= 0 &&
  orderedSettingsText.indexOf('TCP No Delay') > orderedSettingsText.indexOf('Bypass Iranian Websites'),
  'Iran bypass settings must appear before TCP No Delay'
 );
 assert.ok(rulesCheckCalls >= 1, 'Iran rules auto-check runs on startup');
 assert.ok(text(app.toJSON()).includes('Update to 202612240900'));
 await act(() => { button(app, 'Update to 202612240900').props.onClick(); });
 assert.equal(rulesInstallCalls, 1);
 await flush(() => rulesProgressCb?.({ completed: 6, total: 12, currentFile: 'geosite-category-gov-ir.srs', phase: 'downloading' }));
 assert.ok(text(app.toJSON()).includes('Downloading 6/12'));
 await flush(() => rulesInstallPending.shift()!({ version: '202612240900', updatedAt: '2026-12-24T09:00:00Z', fileCount: 18, totalBytes: 1245760 }));
 const afterRulesUpdate = text(app.toJSON());
 assert.ok(afterRulesUpdate.includes('Routing & security rules updated to 202612240900'));
 assert.ok(afterRulesUpdate.includes('202612240900'));
 // AdBlock & Malware/Phishing switches persist and live-apply when connected.
 let adBlockPayloads: any[] = [];
 (api as any).connect = async (p: any) => { adBlockPayloads.push(p); return { success: true }; };
 await flush(() => vpnListener({ status: 'connected', profile: fixtures[0] }));
 const blockAdsToggle = app.root.findByProps({ id: 'block-ads' });
 const blockMalwareToggle = app.root.findByProps({ id: 'block-malware' });
 assert.equal(blockAdsToggle.props.checked, false);
 assert.equal(blockMalwareToggle.props.checked, false);
 await flush(() => blockAdsToggle.props.onChange({ target: { checked: true } }));
 await flush(() => blockMalwareToggle.props.onChange({ target: { checked: true } }));
 assert.equal(adBlockPayloads.at(-1).blockAds, true, 'Enabling Block Ads applies blockAds=true to live connection');
 assert.equal(adBlockPayloads.at(-1).blockMalware, true, 'Enabling Block Malware applies blockMalware=true to live connection');
 assert.equal(JSON.parse(storage.get('vpn-settings')!).blockAds, true);
 assert.equal(JSON.parse(storage.get('vpn-settings')!).blockMalware, true);
 // Phase 2: Start with Windows (Task Scheduler), Auto-Connect & Sticky Smart Auto-Failover (never jumps on startup; toggles live without dropping VPN; switches only on timeout & notifies user).
 let autostartCalls: boolean[] = [];
 (api as any).setAutostart = async (enabled: boolean) => { autostartCalls.push(enabled); return { enabled, method: 'task_scheduler' }; };
 let smartFailoverCalls: boolean[] = [];
 (api as any).setSmartFailover = async (enabled: boolean) => { smartFailoverCalls.push(enabled); };
 (api as any).probeFailoverCandidates = async (cands: any[]) => ({
  cancelled: false,
  pausedTun: false,
  bestProfileId: cands[0]?.id ?? null,
  latency: 84,
  tested: cands.length
 });
 const startWithWinToggle = app.root.findByProps({ id: 'start-with-windows' });
 assert.equal(startWithWinToggle.props.checked, false);
 await flush(() => startWithWinToggle.props.onChange({ target: { checked: true } }));
 assert.equal(autostartCalls.at(-1), true, 'Enabling Start with Windows registers Task Scheduler logon task');
 assert.equal(JSON.parse(storage.get('vpn-settings')!).startWithWindows, true);
 await flush(() => startWithWinToggle.props.onChange({ target: { checked: false } }));
 assert.equal(autostartCalls.at(-1), false, 'Disabling Start with Windows removes Task Scheduler logon task');
 const autoConnectToggle = app.root.findByProps({ id: 'auto-connect' });
 const autoFailoverToggle = app.root.findByProps({ id: 'auto-failover' });
 assert.equal(autoConnectToggle.props.checked, false);
 assert.equal(autoFailoverToggle.props.checked, false);
 const connectsBeforeFailover = adBlockPayloads.length;
 await flush(() => autoConnectToggle.props.onChange({ target: { checked: true } }));
 await flush(() => autoFailoverToggle.props.onChange({ target: { checked: true } }));
 assert.equal(JSON.parse(storage.get('vpn-settings')!).autoConnect, true);
 assert.equal(JSON.parse(storage.get('vpn-settings')!).autoFailover, true);
 assert.equal(smartFailoverCalls.at(-1), true, 'Enabling Smart Auto-Failover arms native watchdog live');
 assert.equal(adBlockPayloads.length, connectsBeforeFailover, 'Toggling Smart Auto-Failover while connected must NOT drop/reconnect active VPN');
 // Verify connect payload uses sticky smartFailover=true and NEVER forces urltest failoverProfiles on startup.
 const tlsFragToggle = app.root.findByProps({ id: 'tls-fragment' });
 await flush(() => tlsFragToggle.props.onChange({ target: { checked: true } }));
 assert.equal(adBlockPayloads.at(-1).tlsFragment, true, 'Enabling TLS Fragment sends tlsFragment=true');
 assert.equal(adBlockPayloads.at(-1).smartFailover, true, 'Connect payload enables sticky smartFailover watchdog');
 assert.equal(adBlockPayloads.at(-1).autoFailover, undefined, 'Connect payload must NEVER pass urltest autoFailover that jumps countries at startup');
 assert.equal(adBlockPayloads.at(-1).failoverProfiles, undefined, 'Connect payload must NEVER inject urltest failoverProfiles');
 // Simulate sustained timeout trigger from Rust watchdog: must switch to healthy sibling gozar-2 AND visibly show Failover banner on HomeScreen!
 assert.ok(typeof failoverTriggerListener === 'function', 'VpnProvider subscribes to onFailoverTriggered');
 await flush(() => failoverTriggerListener({ session: 1, profileId: 'gozar-1', profileName: 'gozar-1', reason: 'Timed out (~10s)' }));
 assert.equal(adBlockPayloads.at(-1).id, 'gozar-2', 'Timeout failover must connect to fastest healthy sibling backup');
 await flush(() => button(app, 'Connection').props.onClick());
 const homeTextAfterFailover = text(app.toJSON());
 assert.ok(homeTextAfterFailover.includes('Smart Failover:') && homeTextAfterFailover.includes('gozar-1') && homeTextAfterFailover.includes('gozar-2') && homeTextAfterFailover.includes('84ms'), 'Home screen must clearly notify user which backup server took over');
 await flush(() => button(app, 'Switch back').props.onClick());
 assert.equal(adBlockPayloads.at(-1).id, 'gozar-1', 'Clicking Switch back returns to the original selected server');
 assert.ok(!text(app.toJSON()).includes('Smart Failover:'), 'Failover banner clears after switching back');
 await flush(() => button(app, 'Settings').props.onClick());
 // Phase 3: Proxy Chaining attaches chainEntryProfile.
 const chainSelect = app.root.findByProps({ id: 'chain-proxy-select' });
 await flush(() => chainSelect.props.onChange({ target: { value: 'sale-1' } }));
 assert.equal(adBlockPayloads.at(-1).chainEntryProfile?.id, 'sale-1', 'Selecting a chain relay attaches chainEntryProfile');
 // Regression: clicking Disconnect while a live Relay reconnect is in-flight must NEVER hang on Disconnecting.
 let stuckConnectResolve: ((v: any) => void) | null = null;
 (api as any).connect = () => new Promise(resolve => { stuckConnectResolve = resolve; });
 (api as any).disconnect = async () => ({ success: true });
 await act(async () => { chainSelect.props.onChange({ target: { value: '' } }); await Promise.resolve(); });
 const sidebarDisconnectBtn = app.root.findAllByType('button').find((b: any) => b.props.className?.includes('sidebar-connect-card'));
 assert.ok(sidebarDisconnectBtn, 'Sidebar disconnect button is available while Relay reconnect runs');
 await flush(() => sidebarDisconnectBtn!.props.onClick());
 assert.ok(!text(app.toJSON()).includes('Disconnecting'), 'Disconnect must resolve immediately and never stay stuck on Disconnecting');
 stuckConnectResolve?.({ success: false, error: 'Connection cancelled' });
 await flush();
 assert.ok(!text(app.toJSON()).includes('Disconnecting'), 'Late cancelled connect must not revert UI back to connected/disconnecting');
 (api as any).connect = async (p: any) => { adBlockPayloads.push(p); return { success: true }; };
 await flush(() => vpnListener({ status: 'connected', profile: fixtures[0] }));
 // Phase 4: Dynamic Kill Switch, Allow LAN, Per-App Split Tunneling, and ikev2:// URI parsing.
 const parsedIkev2 = parseShareLink('ikev2://alice:s3cr3t@vpn.example.com:500?auth=eap&remoteId=gw.example.com#Corp%20IKEv2');
 assert.equal(parsedIkev2?.protocol, 'ikev2');
 assert.equal(parsedIkev2?.username, 'alice');
 assert.equal(parsedIkev2?.password, 's3cr3t');
 assert.equal(parsedIkev2?.ikev2AuthType, 'eap');
 assert.equal(parsedIkev2?.ikev2RemoteId, 'gw.example.com');
 const ksToggle = app.root.findByProps({ id: 'kill-switch' });
 const lanToggle = app.root.findByProps({ id: 'allow-lan' });
 const splitSelect = app.root.findByProps({ id: 'split-tunnel-mode' });
 await flush(() => ksToggle.props.onChange({ target: { checked: true } }));
 await flush(() => lanToggle.props.onChange({ target: { checked: true } }));
 await flush(() => splitSelect.props.onChange({ target: { value: 'exclude' } }));
 assert.equal(adBlockPayloads.at(-1).killSwitch, true, 'Enabling Kill Switch forwards killSwitch=true');
 assert.equal(adBlockPayloads.at(-1).allowLan, true, 'Enabling Allow LAN forwards allowLan=true');
 assert.equal(adBlockPayloads.at(-1).splitTunnelMode, 'exclude', 'Per-App Split Tunneling mode forwards cleanly');
 // Phase 5: Local SVG QR matrix encoder + Encrypted .svpn backup round-trip & wrong-password rejection + Usage History tab.
 const qrMat = encodeQrMatrix('vless://00000000-0000-4000-8000-000000000001@example.com:443?security=tls#Test');
 assert.ok(qrMat.version >= 4 && qrMat.size === qrMat.version * 4 + 17);
 assert.equal(qrMat.modules[0][0], true, 'Top-left QR finder corner is dark');
 assert.equal(qrMat.modules[0][qrMat.size - 1], true, 'Top-right QR finder corner is dark');
 assert.equal(qrMat.modules[qrMat.size - 1][0], true, 'Bottom-left QR finder corner is dark');
 const qrSvg = encodeQrSvgPath(qrMat, 4);
 assert.equal(qrSvg.viewBox, qrMat.size + 8);
 assert.ok(qrSvg.path.length > 100);
 const encryptedSvpn = await encryptSvpnBackup(fixtures as any, [{ id: 's1', name: 'Sub1', url: 'https://example.com/sub', upload: 0, download: 0, total: 0, expire: 0, lastUpdated: 0, createdAt: 0 }], 'Str0ngPass!', 10_000);
 const parsedEnv = JSON.parse(encryptedSvpn);
 assert.equal(parsedEnv.format, 'svpn-v1');
 assert.equal(parsedEnv.cipher, 'AES-256-GCM');
 const restoredSvpn = await decryptSvpnBackup(encryptedSvpn, 'Str0ngPass!');
 assert.equal(restoredSvpn.profiles.length, fixtures.length);
 assert.equal(restoredSvpn.subscriptions.length, 1);
 await assert.rejects(() => decryptSvpnBackup(encryptedSvpn, 'WrongPass!'), /Incorrect password/);
 // Usage screen renders gracefully via getUsageHistory IPC
 (api as any).getUsageHistory = async () => ({
  days: [{ date: '2026-12-25', rx: 1048576, tx: 524288, sessions: 3, durationSec: 1800 }],
  totals: { todayRx: 1048576, todayTx: 524288, weekRx: 1048576, weekTx: 524288, monthRx: 1048576, monthTx: 524288, allRx: 1048576, allTx: 524288, allSessions: 3, allDurationSec: 1800 }
 });
 await flush(() => button(app, 'Usage').props.onClick());
 assert.ok(text(app.toJSON()).includes('Usage History'));
 assert.ok(text(app.toJSON()).includes('1.5 MB'));
 // Phase 6: Bilingual EN/FA + RTL switching updates document dir & UI strings.
 await flush(() => button(app, 'Settings').props.onClick());
 const langSelect = app.root.findByProps({ id: 'app-language-select' });
 await flush(() => langSelect.props.onChange({ target: { value: 'fa' } }));
 assert.equal((globalThis.document.documentElement as any).dir, 'rtl', 'Persian activates RTL direction');
 assert.equal((globalThis.document.documentElement as any).lang, 'fa');
 assert.ok(text(app.toJSON()).includes('تنظیمات'), 'Persian UI strings render immediately');
 await flush(() => langSelect.props.onChange({ target: { value: 'en' } }));
 assert.equal((globalThis.document.documentElement as any).dir, 'ltr', 'English restores LTR direction');
 await flush(() => app.unmount());
 // v2.1.0: OpenVPN (.ovpn + openvpn://) parsing & .svpn backup roundtrip.
 const sampleOvpn = [
  'client',
  'dev tun',
  'proto udp',
  'remote vpn.example.org 1194',
  'script-security 2',
  'up /bin/evil',
  'auth-user-pass',
  '<ca>',
  '-----BEGIN CERTIFICATE-----',
  'MIIBTEST',
  '-----END CERTIFICATE-----',
  '</ca>',
 ].join('\n');
 const parsedOvpnList = parseImportPayload(sampleOvpn, 'Corp OVPN');
 assert.equal(parsedOvpnList.length, 1, '.ovpn payload parses to 1 OpenVPN profile');
 const parsedOvpn = parsedOvpnList[0];
 assert.equal(parsedOvpn.protocol, 'openvpn', '.ovpn text parses as openvpn profile');
 assert.equal(parsedOvpn.name, 'Corp OVPN');
 assert.equal(parsedOvpn.config.address, 'vpn.example.org');
 assert.equal(parsedOvpn.config.port, 1194);
 assert.equal(parsedOvpn.openvpnConfig?.proto, 'udp');
 assert.equal(parsedOvpn.openvpnConfig?.requiresAuth, true);
 assert.ok(parsedOvpn.openvpnConfig?.ovpnContent?.includes('remote vpn.example.org 1194'));
 const ovpnB64 = Buffer.from(sampleOvpn, 'utf8').toString('base64');
 const ovpnLink = parseShareLink(`openvpn://alice:p4ss@vpn.example.org:1194/?ovpn=${encodeURIComponent(ovpnB64)}#Office%20OVPN`);
 assert.equal(ovpnLink?.protocol, 'openvpn', 'openvpn:// URI parses cleanly');
 assert.equal(ovpnLink?.name, 'Office OVPN');
 assert.equal(ovpnLink?.username, 'alice');
 assert.equal(ovpnLink?.password, 'p4ss');
 assert.equal(ovpnLink?.openvpnConfig?.proto, 'udp');
 const ovpnProfile = {
  id: 'ovpn-1',
  name: parsedOvpn.name,
  protocol: 'openvpn',
  serverAddress: parsedOvpn.config.address,
  port: parsedOvpn.config.port,
  openvpnConfig: parsedOvpn.openvpnConfig,
 };
 const ovpnBackup = await encryptSvpnBackup([ovpnProfile as any], [], 'OvpnPass!99', 10_000);
 const ovpnRestored = await decryptSvpnBackup(ovpnBackup, 'OvpnPass!99');
 assert.equal(ovpnRestored.profiles.length, 1);
 assert.equal(ovpnRestored.profiles[0].protocol, 'openvpn');
 assert.equal(ovpnRestored.profiles[0].serverAddress, 'vpn.example.org');
 console.log('PASS: ALL Windows Phases 1-6 + v2.1.0 OpenVPN verified (Protocols, OpenVPN, Parsers, AdBlock, Failover, Fragment, Chaining, KillSwitch, LAN, SplitTunnel, IKEv2, Usage, QR, Encrypted .svpn, Bilingual RTL)')
}
run().then(()=>process.exit(0)).catch(e=>{console.error(e);process.exit(1)})
