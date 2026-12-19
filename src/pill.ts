import {expandFloating} from './floating';
const button=document.getElementById('open');
const refresh=()=>button?.classList.toggle('active',localStorage.getItem('aero.activity')==='active');
refresh();window.addEventListener('storage',refresh);
button?.addEventListener('click',()=>{expandFloating().catch(()=>{})});
