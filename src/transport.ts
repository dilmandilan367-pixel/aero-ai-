import {invoke,Channel,isTauri} from '@tauri-apps/api/core';
export async function aeroFetch(url:string, options:RequestInit={}):Promise<Response>{
 if(!isTauri())return fetch(url,options);
 return new Promise((resolve,reject)=>{
  const channel=new Channel<{status?:number;chunk?:number[];done?:boolean;error?:string}>();
  let controller:ReadableStreamDefaultController<Uint8Array>;let started=false;
  const stream=new ReadableStream<Uint8Array>({start(c){controller=c}});
  channel.onmessage=m=>{if(m.status!=null){started=true;resolve(new Response(stream,{status:m.status,headers:{'Content-Type':url.endsWith('chat')?'text/event-stream':'application/json'}}))}if(m.chunk)controller.enqueue(new Uint8Array(m.chunk));if(m.done)controller.close();if(m.error){if(started)controller.error(Error(m.error));else reject(Error(m.error))}};
  const headers=new Headers(options.headers);invoke('proxy_request',{route:url,key:headers.get('x-aero-key')||'',body:typeof options.body==='string'?options.body:'',channel}).catch(reject);
  options.signal?.addEventListener('abort',()=>{try{controller.error(Error('Request cancelled'))}catch{}reject(Error('Request cancelled'))},{once:true});
 });
}