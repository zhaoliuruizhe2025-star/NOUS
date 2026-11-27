import type * as THREE from 'three';

type Kind = 'opinion' | 'belief' | 'model';
const width = 256, height = 128;
const clamp = (x: number) => Math.max(0, Math.min(1, x));
const mix = (a: number, b: number, t: number) => a + (b - a) * t;
function hash(x: number, y: number, seed: number) {
  let n = Math.imul(x, 374761393) ^ Math.imul(y, 668265263) ^ Math.imul(seed, 1442695041);
  n = Math.imul(n ^ n >>> 13, 1274126177);
  return ((n ^ n >>> 16) >>> 0) / 4294967295;
}
function noise(u: number, v: number, frequency: number, seed: number) {
  const x = u * frequency, y = v * frequency, xi = Math.floor(x), yi = Math.floor(y);
  const tx = (x - xi) ** 2 * (3 - 2 * (x - xi)), ty = (y - yi) ** 2 * (3 - 2 * (y - yi));
  const sample = (dx: number, dy: number) => hash((xi + dx + frequency) % frequency, Math.max(0, yi + dy), seed);
  return mix(mix(sample(0, 0), sample(1, 0), tx), mix(sample(0, 1), sample(1, 1), tx), ty);
}
function terrain(u: number, v: number, seed: number) {
  return .48 * noise(u, v, 5, seed) + .28 * noise(u, v, 13, seed + 7)
    + .16 * noise(u, v, 29, seed + 19) + .08 * noise(u, v, 61, seed + 31);
}
function color(a: readonly number[], b: readonly number[], t: number) {
  return [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)];
}

/** Small, deterministic equirectangular maps. They color real lit sphere geometry. */
export function createCelestialMaterials(T: typeof THREE) {
  const owned: THREE.Texture[] = [];
  function texture(bytes: Uint8Array, srgb = false) {
    const map = new T.DataTexture(bytes, width, height, T.RGBAFormat);
    map.wrapS = T.RepeatWrapping; map.magFilter = T.LinearFilter; map.minFilter = T.LinearMipmapLinearFilter;
    map.generateMipmaps = true; if (srgb) map.colorSpace = T.SRGBColorSpace;
    map.needsUpdate = true; owned.push(map); return map;
  }
  const variants = new Map<string, {map: THREE.Texture; bump: THREE.Texture}>();
  function surface(kind: Kind, variant: number) {
    const key = `${kind}:${variant}`;
    const existing = variants.get(key); if (existing) return existing;
    const pixels = new Uint8Array(width * height * 4), relief = new Uint8Array(width * height * 4);
    const seed = 41 + variant * 71 + (kind === 'opinion' ? 0 : kind === 'belief' ? 311 : 619);
    const rock = [[160, 139, 113], [117, 133, 154], [151, 135, 158], [180, 169, 145]];
    const ice = [[92, 125, 148], [120, 151, 167], [117, 138, 168]];
    for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
      const u = x / width, v = y / height, n = terrain(u, v, seed), fine = noise(u, v, 61, seed + 83);
      let rgb: number[], h: number;
      if (kind === 'opinion' && variant % 4 === 3) {
        const band = Math.sin(v * 54 + n * 7) * .12 + Math.sin(v * 119 + fine * 3) * .035;
        rgb = color([123, 130, 154], [181, 167, 143], clamp(.48 + band + (n - .5) * .42)); h = .45 + band;
      } else if (kind === 'opinion') {
        const base = rock[variant % rock.length], shade = clamp(.43 + (n - .5) * 1.35 + (fine - .5) * .22);
        rgb = color(base.map(c => c * .52), base.map(c => Math.min(255, c * 1.18)), shade); h = n;
      } else {
        const land = clamp((n - (.49 + (variant % 3 - 1) * .025)) * 11);
        const polar = Math.pow(Math.abs(v * 2 - 1), 7);
        const oceanBase = [[37, 77, 110], [67, 105, 130], [42, 91, 103]][variant % 3];
        const lowland = [[94, 120, 110], [142, 157, 155], [121, 136, 106]][variant % 3];
        const highland = [[169, 165, 141], [213, 214, 207], [184, 159, 130]][variant % 3];
        const ocean = color(oceanBase, ice[variant % ice.length], clamp(.24 + n * .32));
        const ground = color(lowland, highland, clamp((fine - .3) * 1.4));
        rgb = color(color(ocean, ground, land), [196, 207, 209], polar * .72);
        h = n * .25 + land * .68;
      }
      const i = (y * width + x) * 4, heightByte = Math.round(clamp(h) * 255);
      for (let c = 0; c < 3; c++) { pixels[i + c] = Math.round(clamp(rgb[c] / 255) * 255); relief[i + c] = heightByte; }
      pixels[i + 3] = relief[i + 3] = 255;
    }
    const maps = {map: texture(pixels, true), bump: texture(relief)}; variants.set(key, maps); return maps;
  }
  const clouds = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const i = (y * width + x) * 4, n = terrain(x / width, y / height, 947);
    clouds[i] = 206; clouds[i + 1] = 220; clouds[i + 2] = 230;
    clouds[i + 3] = Math.round(clamp((n - .54) * 5) * 115);
  }
  const cloudMap = texture(clouds, true);
  return {surface, cloudMap, dispose() { for (const map of owned) map.dispose(); }};
}
