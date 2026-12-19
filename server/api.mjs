const base = process.env.TOKENROUTER_BASE_URL || 'https://api.tokenrouter.io/v1';
export async function api(req,res,next) {
 const url = new URL(req.url,'http://localhost');
 if(!url.pathname.startsWith('/api/')) return next();
 const send=(status,data)=>{res.writeHead(status,{'Content-Type':'application/json','Cache-Control':'no-store'});res.end(JSON.stringify(data))};
 if(!['/api/models','/api/chat'].includes(url.pathname)) return send(404,{error:'Not found'});
 if(req.headers.origin && new URL(req.headers.origin).host !== req.headers.host) return send(403,{error:'Cross-origin request rejected'});
 const key=req.headers['x-aero-key'] || process.env.TOKENROUTER_API_KEY;
 if(!key) return send(401,{error:'Configure your TokenRouter API key in settings.'});
 try {
  let body='';
  if(url.pathname==='/api/chat'){
   if(req.method!=='POST') return send(405,{error:'Method not allowed'});
   for await(const chunk of req){body+=chunk;if(body.length>12000000)return send(413,{error:'Request too large'})}
   const data=JSON.parse(body);if(!data.model||!Array.isArray(data.messages))return send(400,{error:'Model and messages required'});
   body=JSON.stringify({model:data.model,messages:data.messages,temperature:Math.max(0,Math.min(2,Number(data.temperature ?? 0.7))),stream:true});
  } else if(req.method!=='GET') return send(405,{error:'Method not allowed'});
  const upstream=await fetch(base+(url.pathname==='/api/models'?'/models':'/chat/completions'),{method:body?'POST':'GET',headers:{Authorization:'Bearer '+key,'Content-Type':'application/json'},...(body?{body}:{}),signal:AbortSignal.timeout(120000)});
  if(!upstream.ok) return send(upstream.status,{error:upstream.status===429?'Rate limit reached. Try again shortly.':'TokenRouter request failed ('+upstream.status+').'});
  res.writeHead(200,{'Content-Type':body?'text/event-stream':'application/json','Cache-Control':'no-store'});
  for await(const chunk of upstream.body){if(res.destroyed)break;res.write(chunk)}res.end();
 } catch {if(!res.headersSent)send(502,{error:'Unable to reach TokenRouter.'});else res.end()}
}