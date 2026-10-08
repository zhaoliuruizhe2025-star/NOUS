import { useEffect, useRef, useState } from 'react';
import type { Locale } from '../i18n';
import { livingPosition, type LivingNode, type LivingRelation } from '../app/living_self';

type Controls = { zoom: (factor: number) => void; rotate: (x: number, y: number) => void; reset: () => void; focus: (id: string) => void };

export function LivingSelfCanvas({ nodes, relations, selected, onSelect, locale, emptyLabel }: {
  nodes: LivingNode[]; relations: LivingRelation[]; selected?: string; onSelect: (id: string) => void; locale: Locale; emptyLabel?: string;
}) {
  const host = useRef<HTMLDivElement>(null);
  const labels = useRef<HTMLDivElement>(null);
  const controls = useRef<Controls | null>(null);
  const current = useRef({ selected, onSelect });
  const [failed, setFailed] = useState(false);
  const redraw = useRef<(() => void) | null>(null);
  useEffect(() => { current.current = { selected, onSelect }; controls.current?.focus(selected ?? ''); }, [selected, onSelect]);
  useEffect(() => {
    const element = host.current;
    if (!element) return;
    let disposed = false;
    let cleanup = () => {};
    // Lazy loading leaves first-use text and recording independent of GPU availability.
    void Promise.all([import('three'), import('three/addons/controls/OrbitControls.js')]).then(([T, { OrbitControls }]) => {
      if (disposed) return;
      if (!window.WebGL2RenderingContext) throw new Error('WebGL unavailable');
      const renderer = new T.WebGLRenderer({ alpha: true, antialias: true, powerPreference: 'low-power' });
      renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5));
      renderer.setClearColor(0x000000, 0);
      element.prepend(renderer.domElement);
      renderer.domElement.setAttribute('aria-hidden', 'true');
      const scene = new T.Scene();
      const camera = new T.PerspectiveCamera(40, 1, .1, 60);
      camera.position.set(0, .3, 9.5);
      const orbit = new OrbitControls(camera, renderer.domElement);
      orbit.enableDamping = false;
      orbit.enablePan = false;
      orbit.minDistance = 5.5; orbit.maxDistance = 15;
      orbit.minPolarAngle = .35; orbit.maxPolarAngle = Math.PI - .35;
      scene.add(new T.HemisphereLight(0xf5f8f5, 0x667d73, 2.2));
      const key = new T.DirectionalLight(0xfffdf5, 2.5); key.position.set(-4, 6, 7); scene.add(key);
      const fill = new T.DirectionalLight(0xa5bdb0, .85); fill.position.set(5, -2, 1); scene.add(fill);
      // The same-sized, fixed slots are navigational. Shape and animation never encode importance.
      const bloomGeometry = (radius: number, index: number) => {
        // A small asymmetric seed, with a soft upper taper and uneven surface.
        // The variation is deterministic and never represents a psychological weight.
        const geometry = new T.IcosahedronGeometry(radius, 4);
        const position = geometry.getAttribute('position');
        const point = new T.Vector3();
        for (let i = 0; i < position.count; i++) {
          point.fromBufferAttribute(position, i);
          const height = point.y / radius;
          const taper = 1 - .24 * height;
          const drift = 1 + .095 * Math.sin(point.x * 7.2 + index * 1.7) * Math.cos(point.y * 6.1 - index * .9)
            + .06 * Math.sin(point.z * 8.8 + point.y * 3.4 + index);
          position.setXYZ(i, point.x * .78 * taper * drift, point.y * 1.32 * drift,
            point.z * .72 * taper * drift);
        }
        geometry.computeVertexNormals();
        return geometry;
      };
      const haloCanvas = document.createElement('canvas'); haloCanvas.width = haloCanvas.height = 128;
      const haloContext = haloCanvas.getContext('2d');
      if (!haloContext) throw new Error('Canvas unavailable');
      const haloGradient = haloContext.createRadialGradient(64,64,12,64,64,64);
      haloGradient.addColorStop(0,'rgba(184,211,194,.32)');
      haloGradient.addColorStop(.48,'rgba(166,197,181,.13)');
      haloGradient.addColorStop(1,'rgba(166,197,181,0)');
      haloContext.fillStyle = haloGradient; haloContext.fillRect(0,0,128,128);
      const haloTexture = new T.CanvasTexture(haloCanvas);
      const meshes = nodes.map((node, index) => {
        const mesh = new T.Mesh(bloomGeometry(.36,index), new T.MeshStandardMaterial({ color: 0x91ad9e, roughness: .94, metalness: 0, emissive: 0x1b2c25, emissiveIntensity: .12 }));
        mesh.position.set(...livingPosition(index)); mesh.userData.id = node.id; scene.add(mesh);
        const veil = new T.Mesh(bloomGeometry(.5,index+17), new T.MeshPhongMaterial({ color: 0xc1d4c5, transparent: true, opacity: .19, depthWrite: false, shininess: 9, side: T.FrontSide }));
        veil.rotation.set(.2 + index * .2, index * .35, -.2); mesh.add(veil);
        const halo = new T.Sprite(new T.SpriteMaterial({ map: haloTexture, transparent: true, opacity: .55, depthWrite: false }));
        halo.scale.set(1.65,1.65,1); mesh.add(halo);
        return mesh;
      });
      const edges = relations.map(relation => {
        const from = meshes.find(m => m.userData.id === relation.from), to = meshes.find(m => m.userData.id === relation.to);
        if (!from || !to) return null;
        const middle = from.position.clone().add(to.position).multiplyScalar(.5);
        const direction = to.position.clone().sub(from.position);
        const bend = new T.Vector3(-direction.y, direction.x, .65).normalize().multiplyScalar(Math.min(.28, direction.length() * .11));
        const curve = new T.QuadraticBezierCurve3(from.position, middle.add(bend), to.position);
        const edge = new T.Line(new T.BufferGeometry().setFromPoints(curve.getPoints(28)), new T.LineBasicMaterial({ color: 0x6d9180, opacity: .4, transparent: true, depthWrite: false }));
        scene.add(edge); return { edge, relation };
      });
      const reduce = window.matchMedia('(prefers-reduced-motion: reduce)');
      let motionReduced = reduce.matches || document.documentElement.dataset.task031Motion === 'reduce' || document.documentElement.dataset.modelBusy === 'true';
      let visible = true, frame = 0, last = 0;
      const projected = new T.Vector3();
      function draw(time = 0) {
        if (disposed || !visible || document.hidden) return;
        camera.updateMatrixWorld();
        meshes.forEach((mesh, index) => {
          const focused = current.current.selected === mesh.userData.id;
          const breath = motionReduced ? 1 : 1 + .018 * Math.sin(time * .00062 + index * 1.41);
          mesh.scale.setScalar(breath);
          mesh.rotation.y = motionReduced ? 0 : .13 * Math.sin(time * .00018 + index * 1.3);
          mesh.rotation.z = motionReduced ? 0 : .035 * Math.sin(time * .0004 + index * .8);
          (mesh.material as import('three').MeshStandardMaterial).emissiveIntensity = focused ? .37 : .12;
          (mesh.children[1] as import('three').Sprite).material.opacity = focused ? .88 : .55;
          projected.copy(mesh.position).project(camera);
          const label = labels.current?.querySelector<HTMLElement>(`[data-node-index="${meshes.indexOf(mesh)}"]`);
          if (label) {
            const x = (projected.x * .5 + .5) * element!.clientWidth;
            const y = (-projected.y * .5 + .5) * element!.clientHeight;
            label.style.transform = `translate(${x}px, ${y + 31}px) translateX(-50%)`;
            label.style.zIndex = `${Math.round((1 - projected.z) * 1000)}`;
            label.style.visibility = projected.z > 1 || Math.abs(projected.x) > .98 || Math.abs(projected.y) > .98 ? 'hidden' : 'visible';
          }
        });
        edges.forEach(item => { if (item) item.edge.material.opacity = [item.relation.from, item.relation.to].includes(current.current.selected ?? '') ? .68 : .23; });
        renderer.render(scene, camera);
      }
      function schedule(time: number) {
        frame = 0;
        if (disposed || motionReduced || !visible || document.hidden) return;
        if (time - last > 65) { draw(time); last = time; }
        frame = requestAnimationFrame(schedule);
      }
      function wake() { cancelAnimationFrame(frame); frame = 0; draw(); if (!motionReduced && visible && !document.hidden) frame = requestAnimationFrame(schedule); }
      redraw.current = wake;
      const size = () => { const w = element.clientWidth, h = element.clientHeight; if (!w || !h) return; renderer.setSize(w, h); camera.aspect = w / h; camera.updateProjectionMatrix(); draw(); };
      const resize = new ResizeObserver(size); resize.observe(element);
      const intersection = new IntersectionObserver(entries => { visible = entries[0].isIntersecting; wake(); }); intersection.observe(element);
      const reducedChanged = () => { motionReduced = reduce.matches || document.documentElement.dataset.task031Motion === 'reduce' || document.documentElement.dataset.modelBusy === 'true'; wake(); };
      reduce.addEventListener('change', reducedChanged);
      const theme = new MutationObserver(reducedChanged); theme.observe(document.documentElement, { attributes: true, attributeFilter: ['data-task031-motion','data-model-busy'] });
      const orbitChanged = () => draw();
      orbit.addEventListener('change', orbitChanged); document.addEventListener('visibilitychange', wake);
      let down = { x: 0, y: 0 };
      const pointerDown = (event: PointerEvent) => { down = { x: event.clientX, y: event.clientY }; };
      const pointerUp = (event: PointerEvent) => {
        if (Math.hypot(event.clientX - down.x, event.clientY - down.y) > 5) return;
        const rect = renderer.domElement.getBoundingClientRect(), ray = new T.Raycaster();
        ray.setFromCamera(new T.Vector2((event.clientX - rect.left) / rect.width * 2 - 1, -(event.clientY - rect.top) / rect.height * 2 + 1), camera);
        const hit = ray.intersectObjects(meshes, false)[0]; if (hit) current.current.onSelect(hit.object.userData.id as string);
      };
      renderer.domElement.addEventListener('pointerdown', pointerDown); renderer.domElement.addEventListener('pointerup', pointerUp);
      const contextLost = (e: Event) => { e.preventDefault(); cancelAnimationFrame(frame); setFailed(true); };
      renderer.domElement.addEventListener('webglcontextlost', contextLost);
      controls.current = {
        zoom(factor) { const offset = camera.position.clone().sub(orbit.target); offset.setLength(Math.max(orbit.minDistance, Math.min(orbit.maxDistance, offset.length() * factor))); camera.position.copy(orbit.target).add(offset); orbit.update(); draw(); },
        rotate(x, y) { const spherical = new T.Spherical().setFromVector3(camera.position.clone().sub(orbit.target)); spherical.theta += x; spherical.phi = Math.max(.35, Math.min(Math.PI - .35, spherical.phi + y)); camera.position.copy(orbit.target).add(new T.Vector3().setFromSpherical(spherical)); orbit.update(); draw(); },
        reset() { orbit.target.set(0,0,0); camera.position.set(0,.3,9.5); orbit.update(); draw(); },
        focus() { draw(); },
      };
      size(); wake();
      cleanup = () => {
        cancelAnimationFrame(frame); controls.current = null; redraw.current = null; resize.disconnect(); intersection.disconnect(); theme.disconnect(); reduce.removeEventListener('change', reducedChanged); document.removeEventListener('visibilitychange', wake);
        orbit.removeEventListener('change', orbitChanged); orbit.dispose(); renderer.domElement.removeEventListener('pointerdown', pointerDown); renderer.domElement.removeEventListener('pointerup', pointerUp); renderer.domElement.removeEventListener('webglcontextlost', contextLost);
        scene.traverse(object => { if ('geometry' in object) (object.geometry as { dispose(): void }).dispose(); if ('material' in object) { const materials = Array.isArray(object.material) ? object.material : [object.material]; materials.forEach(material => (material as { dispose(): void }).dispose()); } });
        haloTexture.dispose();
        renderer.dispose(); renderer.domElement.remove();
      };
    }).catch(() => { if (!disposed) setFailed(true); });
    return () => { disposed = true; cleanup(); };
  }, [nodes, relations]);
  const zh = locale === 'zh-CN';
  return <div className="living-viewport">
    {failed && <p role="status">{zh ? '此设备暂时无法显示3D。以下文字节点保留完整内容和操作。' : '3D is unavailable on this device. The text nodes retain all content and actions.'}</p>}
    <div ref={host} className={`living-self__stage${failed ? ' living-self__stage--fallback' : ''}`} tabIndex={0} role="group" aria-label={zh ? '我的三维空间。方向键旋转，加减键缩放，Home回到正面。' : 'My 3D space. Arrow keys rotate, plus and minus zoom, Home faces forward.'}
      onKeyDown={e => { const c = controls.current; if (!c || e.target !== e.currentTarget) return; const actions: Record<string, () => void> = { ArrowLeft: () => c.rotate(-.16,0), ArrowRight: () => c.rotate(.16,0), ArrowUp: () => c.rotate(0,-.12), ArrowDown: () => c.rotate(0,.12), '+': () => c.zoom(.88), '=': () => c.zoom(.88), '-': () => c.zoom(1.14), Home: c.reset }; if (actions[e.key]) { e.preventDefault(); actions[e.key](); } }}>
      <div ref={labels} className="living-labels">{nodes.map((node, index) => <button key={node.id} data-node-index={index} type="button" className={`living-node living-node--${node.kind}`} aria-pressed={selected === node.id} onClick={() => onSelect(node.id)}><span>{node.status}</span><strong>{node.title}</strong></button>)}</div>
      {!nodes.length && <p className="living-space-empty">{emptyLabel ?? (zh ? '这个空间，从你愿意分享的第一件事开始。' : 'This space begins with something you choose to share.')}</p>}
    </div>
    <div className="living-camera-controls"><p>{zh ? '拖动旋转 · 滚轮缩放 · 点击查看' : 'Drag to rotate · Scroll to zoom · Select to inspect'}</p><button onClick={() => controls.current?.zoom(.85)} aria-label={zh ? '放大' : 'Zoom in'}>+</button><button onClick={() => controls.current?.zoom(1.18)} aria-label={zh ? '缩小' : 'Zoom out'}>−</button><button onClick={() => controls.current?.reset()}>{zh ? '回到正面' : 'Face forward'}</button></div>
  </div>;
}
