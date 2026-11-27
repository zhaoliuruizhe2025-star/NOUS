export type Point3 = [number, number, number];
/** Prefix-stable blue-noise-style volume sampling. No semantic claim is encoded
 * in distance. Each slot samples a ball, not a shell/grid; rejection enforces a
 * physical clearance. The seed and growth depend on slot, never total count. */
export function livingVolume(count: number): Point3[] {
  const points: Point3[] = [], cells = new Map<string, Point3[]>(), clearance = 2.5;
  let state = 0x52f19a3;
  const random = () => { state += 0x6d2b79f5; let t = state; t = Math.imul(t ^ t >>> 15, t | 1); t ^= t + Math.imul(t ^ t >>> 7, t | 61); return ((t ^ t >>> 14) >>> 0) / 4294967296; };
  for (let i = 0; i < count; i++) {
    let attempt = 0;
    while (true) {
      const radius = Math.max(6, 2 * Math.cbrt(i + 12)) * (1 + Math.floor(attempt++ / 200) * .08);
      const z = 2 * random() - 1, theta = random() * Math.PI * 2, r = radius * Math.cbrt(random()), xy = Math.sqrt(1-z*z);
      const p: Point3 = [r*xy*Math.cos(theta), r*xy*Math.sin(theta), r*z];
      const cell = p.map(v=>Math.floor(v/clearance)); let valid = true;
      for(let x=-1;x<=1&&valid;x++)for(let y=-1;y<=1&&valid;y++)for(let z=-1;z<=1&&valid;z++){
        for(const q of cells.get(`${cell[0]+x}:${cell[1]+y}:${cell[2]+z}`)??[])if(Math.hypot(p[0]-q[0],p[1]-q[1],p[2]-q[2])<clearance){valid=false;break;}
      }
      if(!valid)continue;
      points.push(p); const key=cell.join(':');cells.set(key,[...(cells.get(key)??[]),p]);break;
    }
  }
  return points;
}
