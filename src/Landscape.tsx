import React,{useId} from 'react';

// Seeded geometry keeps the landscape consistent across windows and renders.
function random(seed:number){return ()=>{seed=(seed*1664525+1013904223)>>>0;return seed/4294967296}}
const rand=random(7143);
const stars=Array.from({length:145},(_,i)=>({x:rand()*1440,y:rand()*560,r:.45+rand()*1.15,delay:-rand()*9,opacity:.18+rand()*.48}));
function ridge(base:number,amplitude:number,seed:number){
 const r=random(seed),n=180,coarse=Array.from({length:22},()=>r());
 const points=Array.from({length:n+1},(_,i)=>{
  const t=i/n*20,k=Math.floor(t),f=t-k;
  const smooth=coarse[k]*(1-f)+coarse[k+1]*f;
  const detail=(r()-.5)*amplitude*.15;
  return [Math.round(i/n*1480-20),Math.round(base+(smooth-.5)*amplitude*2+detail)];
 });
 const line=points.map(([x,y],i)=>(i?'L':'M')+x+' '+y).join(' ');
 return {points,line,fill:line+' L1460 820 L-20 820 Z'};
}
const layers=[ridge(415,102,52),ridge(493,110,219),ridge(579,98,97),ridge(676,88,431),ridge(755,68,83)];
export function Landscape(){
 const id=useId().replace(/:/g,'');
 return <div className="aero-landscape" aria-hidden="true">
  <svg viewBox="0 0 1440 800" preserveAspectRatio="xMidYMax slice">
   <defs>
    <linearGradient id={id+'sky'} x1="0" y1="0" x2="0" y2="1"><stop stopColor="#080f24"/><stop offset=".55" stopColor="#17346b"/><stop offset="1" stopColor="#426ba2"/></linearGradient>
    <radialGradient id={id+'halo'}><stop stopColor="#7b9ee9" stopOpacity=".46"/><stop offset="1" stopColor="#416fc2" stopOpacity="0"/></radialGradient>
    {['#355784','#294773','#20375c','#182b49','#101e37'].map((c,i)=><linearGradient key={i} id={id+'m'+i} x1="0" y1="0" x2=".2" y2="1"><stop stopColor={c}/><stop offset="1" stopColor={['#294574','#20385e','#1a2d4d','#14233d','#101a30'][i]}/></linearGradient>)}
   </defs>
   <path fill={'url(#'+id+'sky)'} d="M0 0H1440V800H0Z"/>
   <ellipse className="sky-halo" cx="1050" cy="330" rx="620" ry="370" fill={'url(#'+id+'halo)'}/>
   <g>{stars.map((s,i)=><circle key={i} className={i%4===0?'star-twinkle':''} cx={s.x} cy={s.y} r={s.r} fill="#c7dcff" opacity={s.opacity} style={{animationDelay:s.delay+'s'}}/>)}</g>
   {layers.map((l,i)=><g key={i} className={'ridge ridge-'+i}>
    <path d={l.fill} fill={'url(#'+id+'m'+i+')'}/>
    <path d={l.line} fill="none" stroke="#a2c4ff" strokeOpacity={.23-i*.026} strokeWidth="1.5"/>
    {l.points.map(([x,y],j)=>{if(j<2||j>178||j%3!==0)return null;let prev=l.points[j-2],next=l.points[j+2];if(y>prev[1]||y>next[1])return null;return <path key={j} d={'M'+x+' '+y+' L'+(x+18)+' '+(y+24)+' L'+(x+33)+' '+(y+62)+' L'+(x+4)+' '+(y+22)+' Z'} fill="#9dbde7" opacity={.12-i*.015}/>})}
   </g>)}
  </svg>
 </div>
}
