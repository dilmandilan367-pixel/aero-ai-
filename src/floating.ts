import {getCurrentWindow} from '@tauri-apps/api/window';import {LogicalSize,PhysicalPosition} from '@tauri-apps/api/dpi';
async function resize(width:number,height:number,delta:number){const w=getCurrentWindow();const p=await w.outerPosition();const scale=await w.scaleFactor();await w.setSize(new LogicalSize(width,height));await w.setPosition(new PhysicalPosition(Math.max(0,Math.round(p.x+delta*scale)),p.y))}
export async function expandFloating(){await resize(760,650,-305);location.href='/index.html?floating=1'}
export async function collapseFloating(){await resize(150,48,305);location.href='/pill.html'}
