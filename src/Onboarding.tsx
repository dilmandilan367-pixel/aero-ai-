import React,{useEffect,useState} from 'react';
import {motion,AnimatePresence} from 'framer-motion';
import {ArrowRight,ArrowLeft,KeyRound,Mic,ShieldCheck,Check,MessageSquare,Volume2,X,Sparkles} from 'lucide-react';
import {AeroIcon} from './icon';
import {Landscape} from './Landscape';

type Props={keyValue:string;setKey:(s:string)=>void;model:string;setModel:(s:string)=>void;models:string[];discover:()=>Promise<void>;speak:boolean;setSpeak:(b:boolean)=>void;error:string;finish:()=>Promise<void>;close:()=>void};
const examples=['Summarize my notes','Help me plan my week','Explain this code','Draft a thoughtful reply'];
export function Onboarding(p:Props){
 const [step,setStep]=useState(0),[example,setExample]=useState(0),[checking,setChecking]=useState(false);
 useEffect(()=>{const t=window.setInterval(()=>setExample(v=>(v+1)%examples.length),3400);return()=>clearInterval(t)},[]);
 useEffect(()=>{const h=(e:KeyboardEvent)=>{if(e.key==='Escape')p.close()};window.addEventListener('keydown',h);return()=>window.removeEventListener('keydown',h)},[p.close]);
 async function discover(){setChecking(true);try{await p.discover()}finally{setChecking(false)}}
 return <div className="tour" role="dialog" aria-modal="true" aria-label="Set up AERO AI">
  <Landscape/><div className="tour-shade"/>
  <button className="tour-close" aria-label="Close setup" onClick={p.close}><X size={20}/></button>
  <div className="tour-rail" aria-label="Setup progress">{[0,1,2,3].map(i=><button key={i} aria-label={'Step '+(i+1)} aria-current={step===i?'step':undefined} className={step===i?'active':''} onClick={()=>setStep(i)}>{Array.from({length:5},(_,k)=><i key={k}/>)}</button>)}</div>
  <div className="tour-body">
   <AnimatePresence mode="wait" initial={false}>
    <motion.div key={step} className="tour-slide" initial={{opacity:0,y:18,filter:'blur(5px)'}} animate={{opacity:1,y:0,filter:'blur(0px)'}} exit={{opacity:0,y:-10,filter:'blur(4px)'}} transition={{duration:.28}}>
     {step===0&&<div className="tour-intro">
      <div className="tour-demo"><span className="aero-tile"><AeroIcon size={44}/></span><AnimatePresence mode="wait"><motion.span key={example} initial={{opacity:0,y:7}} animate={{opacity:1,y:0}} exit={{opacity:0,y:-7}}>{examples[example]}</motion.span></AnimatePresence><span className="demo-wave">{Array.from({length:7},(_,i)=><i key={i} style={{animationDelay:i*-.13+'s'}}/>)}</span></div>
      <div className="tour-intro-copy"><div className="tour-kicker">AERO AI</div><h1>Your AI, within reach.</h1><p>Ask by voice or type a message. AERO stays close in a floating window, ready whenever you need it.</p></div>
     </div>}
     {step===1&&<><div className="tour-kicker">CONNECTION</div><h1>Connect your AI</h1><p>Choose a TokenRouter model and connect your account. You can change this later.</p>
      <div className="connection-panel"><div className="connection-heading"><span className="tour-symbol"><Sparkles size={21}/></span><div><b>TokenRouter</b><small>Multi-model API connection</small></div><Check size={19}/></div>
       <label>API key<input autoComplete="off" type="password" placeholder="Enter your TokenRouter key" value={p.keyValue} onChange={e=>p.setKey(e.target.value)}/></label>
       <div className="tour-field"><label>Model<input list="tour-models" placeholder="Select or enter model ID" value={p.model} onChange={e=>p.setModel(e.target.value)}/></label><button className="tour-secondary" onClick={discover} disabled={checking}>{checking?'Discovering…':'Discover models'}</button></div>
       <datalist id="tour-models">{p.models.map(m=><option key={m} value={m}/>)}</datalist>
       <small>On Windows, your key is saved to Credential Manager when you finish setup.</small>
      </div></>}
     {step===2&&<><div className="tour-kicker">PREFERENCES</div><h1>You're in control</h1><p>Set up the way you want to interact with AERO.</p>
      <div className="tour-options">
       <div><span className="tour-symbol"><MessageSquare size={21}/></span><section><b>Type messages</b><small>Always available in your workspace</small></section><span className="on-badge">On</span></div>
       <div><span className="tour-symbol"><Mic size={21}/></span><section><b>Voice input</b><small>Use the microphone button when you want to speak</small></section></div>
       <div><span className="tour-symbol"><Volume2 size={21}/></span><section><b>Spoken responses</b><small>Read answers aloud with your system voice</small></section><button role="switch" aria-checked={p.speak} aria-label="Spoken responses" className={'switch '+(p.speak?'on':'')} onClick={()=>p.setSpeak(!p.speak)}><i/></button></div>
       <div><span className="tour-symbol"><ShieldCheck size={21}/></span><section><b>Privacy</b><small>Microphone access is requested only when you start listening</small></section></div>
      </div></>}
     {step===3&&<><div className="tour-kicker">READY</div><h1>Meet your floating pill</h1><p>Click the pill to open AERO. Use the microphone for voice input and the close button to collapse the window.</p>
      <div className="ready-preview"><span className="aero-tile"><AeroIcon size={44}/></span><b>AERO</b><span className="preview-dot"/></div>
      <div className="ready-note"><Check size={18}/> Your workspace is ready to configure and use.</div></>}
     {p.error&&<div role="alert" className="tour-error">{p.error}</div>}
    </motion.div>
   </AnimatePresence>
  </div>
  <div className="tour-footer"><div>{step>0&&<button className="tour-back" onClick={()=>setStep(step-1)} aria-label="Previous step"><ArrowLeft size={20}/></button>}<span>Step {step+1} of 4</span></div>
   <button className="tour-next" onClick={()=>step===3?p.finish():setStep(step+1)}>{['Set up AERO','Continue','Continue','Finish setup'][step]} <ArrowRight size={18}/></button>
  </div>
 </div>
}
