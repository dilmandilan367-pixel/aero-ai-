import test,{before,after} from 'node:test';
import assert from 'node:assert/strict';
import http from 'node:http';
let upstream,proxy,base,seen,mode='ok';
const listen=s=>new Promise(ok=>s.listen(0,'127.0.0.1',ok));
before(async()=>{
 upstream=http.createServer(async(req,res)=>{
  let body='';for await(const c of req)body+=c;
  seen={url:req.url,auth:req.headers.authorization,body};
  if(mode==='limited'){res.writeHead(429);return res.end()}
  if(req.url==='/v1/models'){res.setHeader('Content-Type','application/json');return res.end(JSON.stringify({data:[{id:'test-model'}]}))}
  res.writeHead(200,{'Content-Type':'text/event-stream'});
  res.end('data: {"choices":[{"delta":{"content":"Hello"}}]}\n\ndata: [DONE]\n\n');
 });
 await listen(upstream);
 process.env.TOKENROUTER_BASE_URL='http://127.0.0.1:'+upstream.address().port+'/v1';
 const {api}=await import('../server/api.mjs');
 proxy=http.createServer((q,r)=>api(q,r,()=>r.end()));await listen(proxy);
 base='http://127.0.0.1:'+proxy.address().port;
});
after(()=>{proxy?.close();upstream?.close()});
const headers={'x-aero-key':'test-key'};
test('unknown endpoints are rejected',async()=>assert.equal((await fetch(base+'/api/nope')).status,404));
test('cross-origin requests are rejected',async()=>assert.equal((await fetch(base+'/api/models',{headers:{...headers,origin:'https://example.invalid'}})).status,403));
test('model discovery forwards credentials to provider',async()=>{let r=await fetch(base+'/api/models',{headers});assert.equal(r.status,200);assert.equal((await r.json()).data[0].id,'test-model');assert.equal(seen.auth,'Bearer test-key')});
test('chat streams provider chunks',async()=>{let r=await fetch(base+'/api/chat',{method:'POST',headers:{...headers,'Content-Type':'application/json'},body:JSON.stringify({model:'test-model',messages:[{role:'user',content:'Hi'}]})});assert.equal(r.status,200);assert.match(await r.text(),/\[DONE\]/);assert.equal(JSON.parse(seen.body).stream,true)});
test('rate limits produce a readable error',async()=>{mode='limited';try{let r=await fetch(base+'/api/models',{headers});assert.equal(r.status,429);assert.match((await r.json()).error,/Rate limit/)}finally{mode='ok'}});
