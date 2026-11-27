import { livingVolume } from './living_volume';
export type SlotCache = Record<string, number>;
const key = 'nous:living-slots:v1';
let cleared = false;

export function clearLivingSlots(): void {
  cleared = true;
  try { localStorage.removeItem(key); } catch { /* Storage unavailable. */ }
}
/** A slot is navigation only. Persist tombstones so rejecting one node never
 * moves its neighbors; IDs, not private statements, are stored in this cache. */
export function allocateLivingSlots(ids: string[], previous: SlotCache = {}): SlotCache {
  const slots:SlotCache = Object.fromEntries(Object.entries(previous).filter(([,v])=>Number.isSafeInteger(v)&&v>=0&&v<100000));
  let next = Object.values(slots).reduce((m,v)=>Math.max(m,v),-1)+1;
  for(const id of [...ids].sort()) if(!Object.prototype.hasOwnProperty.call(slots,id))slots[id]=next++;
  return slots;
}
export function cachedLivingPositions(ids: string[]): Map<string,[number,number,number]> {
  let old:SlotCache={};
  try { const parsed:unknown=JSON.parse(localStorage.getItem(key)??'{}');if(parsed&&typeof parsed==='object'&&!Array.isArray(parsed)) old=parsed as SlotCache; }catch{/* Storage disabled: deterministic session layout. */}
  const slots=allocateLivingSlots(ids,old);
  try{if(!cleared)localStorage.setItem(key,JSON.stringify(slots));}catch{/* Content remains available. */}
  const points=livingVolume(Math.max(-1,...ids.map(id=>slots[id]))+1);
  return new Map(ids.map(id=>[id,points[slots[id]]]));
}
