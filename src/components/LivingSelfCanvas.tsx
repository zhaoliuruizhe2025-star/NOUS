import { SpaceLayer } from './SpaceInteraction';
import { type ReactNode, useEffect, useMemo, useRef, useState } from 'react';
import { formatCount, getMessages, type Locale } from '../i18n';
import { type LivingNode, type LivingRelation } from '../app/living_self';
import { cachedLivingPositions } from '../app/living_layout';

type Controls = { zoom: (factor: number) => void; rotate: (x: number, y: number) => void; reset: () => void; focus: (id: string) => void; measure: () => Promise<string>; inspect: () => string; view: (axis: 'front'|'side'|'top') => void };

export function LivingSelfCanvas({ nodes, relations, selected, onSelect, locale, emptyLabel, onClear, immersive = false, toolsOpen = false, onToolsClose = () => {}, onToolsDismiss, toolsExtra }: {
  nodes: LivingNode[]; relations: LivingRelation[]; selected?: string; onSelect: (id: string) => void; locale: Locale; emptyLabel?: string; onClear?: () => void; immersive?: boolean; toolsOpen?: boolean; onToolsClose?: () => void; onToolsDismiss?: () => void; toolsExtra?: ReactNode;
}) {
  const idsKey = JSON.stringify(nodes.map(n=>n.id));
  const visualKey = JSON.stringify(nodes.map(n=>[n.id,n.kind,n.category]));
  const visualKinds = useMemo(()=>JSON.parse(visualKey) as [string,LivingNode['kind'],LivingNode['category']][],[visualKey]);
  const edgesKey = JSON.stringify(relations);
  const nodeIds = useMemo(()=>JSON.parse(idsKey) as string[],[idsKey]);
  const renderRelations = useMemo(()=>JSON.parse(edgesKey) as LivingRelation[],[edgesKey]);
  const host = useRef<HTMLDivElement>(null);
  const labels = useRef<HTMLDivElement>(null);
  const controls = useRef<Controls | null>(null);
  const current = useRef({ selected, onSelect, onClear });
  const [failed, setFailed] = useState(false);
  const [query,setQuery]=useState('');
  const [measurement,setMeasurement]=useState('');
  const [inspectionOpen,setInspectionOpen]=useState(false);
  const hovered=useRef<string|undefined>(undefined);
  const qa = (window as Window & {__NOUS_ISOLATED_QA__?:boolean}).__NOUS_ISOLATED_QA__ === true;
  useEffect(()=>{const key=(e:KeyboardEvent)=>{if(!host.current||host.current.closest('[hidden],[inert]')||document.querySelector('[data-space-layer]')||e.altKey||e.ctrlKey||e.metaKey)return;const c=controls.current;if(!c)return;if(e.key==='Home'&&!(e.target instanceof Element&&e.target.closest('input,textarea,select,[contenteditable=true]'))){e.preventDefault();c.reset();return;}if(!qa)return;const axes:Record<string,'front'|'side'|'top'>={F6:'front',F7:'side',F8:'top'};if(axes[e.key]){e.preventDefault();c.view(axes[e.key]);}else if(e.key==='F9'||e.key==='F10'){e.preventDefault();setInspectionOpen(true);if(e.key==='F9')setMeasurement(c.inspect());else{setMeasurement('Measuring…');void c.measure().then(setMeasurement);}}};window.addEventListener('keydown',key);return()=>window.removeEventListener('keydown',key);},[qa]);
  const cameraState = useRef<{position:number[];target:number[]}|undefined>(undefined);
  const redraw = useRef<(() => void) | null>(null);
  useEffect(() => { current.current = { selected, onSelect, onClear }; redraw.current?.(); }, [selected, onSelect, onClear]);
  useEffect(() => { controls.current?.focus(selected ?? ''); }, [selected]);
  useEffect(() => {
    const element = host.current;
    if (!element) return;
    let disposed = false;
    let cleanup = () => {};
    // Lazy loading leaves first-use text and recording independent of GPU availability.
    void Promise.all([import('three'), import('three/addons/controls/OrbitControls.js'), import('./living_edges'), import('./cosmic_scene'), import('./celestial_materials')]).then(([T, { OrbitControls }, { createLivingEdge }, { createCosmos }, { createCelestialMaterials }]) => {
      if (disposed) return;
      if (!window.WebGL2RenderingContext) throw new Error('WebGL unavailable');
      const renderer = new T.WebGLRenderer({ alpha: false, antialias: true, powerPreference: 'low-power' });
      renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5));
      renderer.setClearColor(0x080d19, 1);
      element.prepend(renderer.domElement);
      renderer.domElement.setAttribute('aria-hidden', 'true');
      const scene = new T.Scene();
      const positions=cachedLivingPositions(nodeIds);
      const box=new T.Box3().setFromPoints([...positions.values()].map(p=>new T.Vector3(...p)));
      const center=nodeIds.length?box.getCenter(new T.Vector3()):new T.Vector3();
      const extent=Math.max(3,...[...positions.values()].map(p=>new T.Vector3(...p).distanceTo(center)))+.8;
      const cosmos=createCosmos(T,scene,extent);
      const celestial=createCelestialMaterials(T);
      let overview=!cameraState.current;
      const fitDistance=()=>extent/Math.sin(Math.min(T.MathUtils.degToRad(20),Math.atan(Math.tan(T.MathUtils.degToRad(20))*camera.aspect)))*1.06;
      const overviewPosition=()=>center.clone().add(new T.Vector3(.85,.5,1.4).normalize().multiplyScalar(fitDistance()));
      const camera = new T.PerspectiveCamera(40, 1, .1, Math.max(100,extent*8));
      camera.position.copy(overviewPosition());
      const orbit = new OrbitControls(camera, renderer.domElement);
      orbit.enableDamping = false;
      orbit.enablePan = true;
      orbit.minDistance = 2.5; orbit.maxDistance = Math.max(45,extent*6);
      orbit.target.copy(center);
      if(cameraState.current){camera.position.fromArray(cameraState.current.position);orbit.target.fromArray(cameraState.current.target);orbit.update();}
      orbit.minPolarAngle = .35; orbit.maxPolarAngle = Math.PI - .35;
      scene.add(new T.HemisphereLight(0x9db3d2, 0x1a2339, 1.1));
      const key = new T.DirectionalLight(0xe2e9ff, 1.9); key.position.set(-4, 6, 7); scene.add(key);
      const fill = new T.DirectionalLight(0x7d84ac, .4); fill.position.set(5, -2, 1); scene.add(fill);
      // Stable, data-bound bodies. Category changes shape, never evidential authority.
      const bloomGeometry = (radius: number, index: number, thought = false) => {
        const geometry = new T.IcosahedronGeometry(radius, nodeIds.length>80?1:nodeIds.length>24?2:3);
        const position = geometry.getAttribute('position');
        const point = new T.Vector3();
        for (let i = 0; i < position.count; i++) {
          point.fromBufferAttribute(position, i);
          const drift = 1 + (thought?.14:.045) * Math.sin(point.x * 7.2 + index * 1.7) * Math.cos(point.y * 6.1 - index * .9)
            + (thought?.09:.025) * Math.sin(point.z * 8.8 + point.y * 3.4 + index);
          position.setXYZ(i, point.x * drift, point.y * drift, point.z * drift);
        }
        geometry.computeVertexNormals();
        return geometry;
      };
      const haloCanvas = document.createElement('canvas'); haloCanvas.width = haloCanvas.height = 128;
      const haloContext = haloCanvas.getContext('2d');
      if (!haloContext) throw new Error('Canvas unavailable');
      const haloGradient = haloContext.createRadialGradient(64,64,12,64,64,64);
      haloGradient.addColorStop(0,'rgba(180,196,233,.31)');
      haloGradient.addColorStop(.48,'rgba(154,177,221,.12)');
      haloGradient.addColorStop(1,'rgba(154,177,221,0)');
      haloContext.fillStyle = haloGradient; haloContext.fillRect(0,0,128,128);
      const haloTexture = new T.CanvasTexture(haloCanvas);
      const highDensity=nodeIds.length>80;
      const meshes = nodeIds.map((id, index) => {
        const [,kind,category]=visualKinds[index];
        const type=kind==='model'?'model':kind==='belief'||category==='belief'?'belief':kind==='thought'||category==='thought'?'thought':'opinion';
        const radius=type==='thought'?.18:type==='belief'?.46:type==='model'?.53:.33;
        const thought=type==='thought';
        const surface=thought?bloomGeometry(radius,index,true):new T.SphereGeometry(radius,highDensity?16:32,highDensity?10:20);
        let material: import('three').MeshStandardMaterial;
        if(thought){
          const palette=[0xaab5c7,0x9baac5,0xb7a9c2],baseColor=new T.Color(palette[index%palette.length]);
          const points=surface.getAttribute('position'),colors=new Float32Array(points.count*3);
          for(let vertex=0;vertex<points.count;vertex++){
            const shade=baseColor.clone().multiplyScalar(.72+.27*Math.sin(vertex*2.4+index*1.7));
            colors.set([shade.r,shade.g,shade.b],vertex*3);
          }
          surface.setAttribute('color',new T.BufferAttribute(colors,3));
          material=new T.MeshStandardMaterial({color:0xffffff,vertexColors:true,flatShading:true,roughness:.93,emissive:0x687996,emissiveIntensity:.2});
        }else{
          const maps=celestial.surface(type,index%(type==='opinion'?4:3));
          material=new T.MeshStandardMaterial({map:maps.map,bumpMap:maps.bump,bumpScale:type==='opinion'?.035:.018,roughness:type==='opinion'?.84:.76,metalness:.015,emissive:0x142137,emissiveIntensity:.1});
        }
        const mesh = new T.Mesh(surface,material);
        mesh.position.set(...positions.get(id)!); mesh.userData.id = id; mesh.userData.type=type; scene.add(mesh);
        if(!highDensity){
          if(type==='belief'||type==='model'){
            const clouds=new T.Mesh(new T.SphereGeometry(radius*1.018,32,20),new T.MeshBasicMaterial({map:celestial.cloudMap,transparent:true,opacity:.57,depthWrite:false}));
            clouds.rotation.set(.2+index*.12,index*.47,-.12); mesh.add(clouds);
            const atmosphere=new T.Mesh(new T.SphereGeometry(radius*1.065,24,16),new T.ShaderMaterial({
              transparent:true,depthWrite:false,
              vertexShader:'varying vec3 vNormal; varying vec3 vWorld; void main(){vNormal=normalize(mat3(modelMatrix)*normal);vWorld=(modelMatrix*vec4(position,1.0)).xyz;gl_Position=projectionMatrix*viewMatrix*vec4(vWorld,1.0);}',
              fragmentShader:'varying vec3 vNormal; varying vec3 vWorld; void main(){float rim=pow(1.0-max(dot(normalize(vNormal),normalize(cameraPosition-vWorld)),0.0),3.2);gl_FragColor=vec4(0.42,0.59,0.73,rim*0.20);}'
            })); mesh.add(atmosphere);
          }else if(type==='opinion'&&index%11===0){
            const ring=new T.Mesh(new T.RingGeometry(radius*1.2,radius*1.42,40),new T.MeshBasicMaterial({color:0xb7b3b6,transparent:true,opacity:.2,side:T.DoubleSide,depthWrite:false}));
            ring.rotation.x=.48;mesh.add(ring);
          }
          const halo = new T.Sprite(new T.SpriteMaterial({ map: haloTexture, transparent: true, opacity: .55, depthWrite: false }));
          halo.scale.set(radius*2.8,radius*2.8,1); mesh.add(halo);mesh.userData.halo=halo;
        }
        if(thought&&!highDensity){
          const tail=new T.BufferGeometry(),coords:number[]=[],colors:number[]=[];
          for(let segment=0;segment<5;segment++){
            for(const t of [segment/5,(segment+1)/5]){coords.push(-radius*(.9+t*3.3),radius*(.13+t*.45),-radius*t*.65);const fade=(1-t)*.72;colors.push(fade*.66,fade*.78,fade);}
          }
          tail.setAttribute('position',new T.Float32BufferAttribute(coords,3));tail.setAttribute('color',new T.Float32BufferAttribute(colors,3));
          mesh.add(new T.LineSegments(tail,new T.LineBasicMaterial({vertexColors:true,transparent:true,opacity:.55,depthWrite:false})));
        }
        return mesh;
      });
      const meshById = new Map(meshes.map(m => [m.userData.id as string, m]));
      const neighbors = new Map<string, Set<string>>();
      const edges = renderRelations.map(relation => {
        const from = meshById.get(relation.from), to = meshById.get(relation.to);
        if (!from || !to) return null;
        for (const [a,b] of [[relation.from,relation.to],[relation.to,relation.from]]) {
          if (!neighbors.has(a)) neighbors.set(a,new Set());
          neighbors.get(a)!.add(b);
        }
        const item = createLivingEdge(from.position, to.position, relation);
        scene.add(item.edge); return item;
      });
      const reduce = window.matchMedia('(prefers-reduced-motion: reduce)');
      let motionReduced = nodeIds.length>80 || reduce.matches || document.documentElement.dataset.task031Motion === 'reduce' || document.documentElement.dataset.modelBusy === 'true';
      let visible = true, frame = 0, last = 0, transition = 0, meteorActive = false;
      const projected = new T.Vector3();
      const labelElements=labels.current?.querySelectorAll<HTMLElement>('[data-node-index]');
      function draw(time = performance.now()) {
        if (disposed || !visible || document.hidden) return;
        meteorActive=cosmos.update(time,motionReduced||!document.hasFocus());
        camera.updateMatrixWorld();
        const labelCandidates: {index:number;x:number;y:number;z:number;focused:boolean}[]=[];
        meshes.forEach((mesh, index) => {
          const focused = current.current.selected === mesh.userData.id;
          const related = neighbors.get(current.current.selected ?? '')?.has(mesh.userData.id);
          const breath = motionReduced ? 1 : 1 + .018 * Math.sin(time * .00062 + index * 1.41);
          mesh.scale.setScalar(breath);
          mesh.rotation.y = motionReduced ? index*.32 : time*(mesh.userData.type==='thought'?.00006:.000025)+index*.32;
          mesh.rotation.z = motionReduced ? 0 : .025 * Math.sin(time * .00032 + index * .8);
          (mesh.material as import('three').MeshStandardMaterial).emissiveIntensity = focused ? .29 : related ? .21 : mesh.userData.type==='thought'?.13+.05*Math.sin(time*.0012+index):.1;
          const halo=mesh.userData.halo as import('three').Sprite|undefined;
          if(halo)halo.material.opacity = focused ? .88 : .55;
          projected.copy(mesh.position).project(camera);
          const label = labelElements?.[index];
          if (label) {
            const x = (projected.x * .5 + .5) * element!.clientWidth;
            const y = (-projected.y * .5 + .5) * element!.clientHeight;
            label.style.transform = `translate(${x}px, ${y + 31}px) translateX(-50%)`;
            label.style.zIndex = `${Math.round((1 - projected.z) * 1000)}`;
            label.style.visibility = 'hidden';
            if((focused || hovered.current===mesh.userData.id) && projected.z < 1 && Math.abs(projected.x)<.95 && Math.abs(projected.y)<.88) labelCandidates.push({index,x,y:y+31,z:projected.z,focused});
          }
        });
        const occupied: {x:number;y:number}[]=[];
        for(const p of labelCandidates.sort((a,b)=>Number(b.focused)-Number(a.focused)||a.z-b.z)) {
          if(!p.focused&&occupied.some(q=>Math.abs(p.x-q.x)<142&&Math.abs(p.y-q.y)<50))continue;
          if(labelElements?.[p.index])labelElements[p.index].style.visibility='visible';
          occupied.push(p);
        }
        edges.forEach(item => { if (item) { const active=[item.relation.from,item.relation.to].includes(current.current.selected??'');item.material.opacity=active ? .82 : .36;item.material.color.setHex(active?0xa8bdd7:item.reported?0x8198ae:0x7385a2); } });
        renderer.render(scene, camera);
      }
      function schedule(time: number) {
        frame = 0;
        if (disposed || motionReduced || !visible || document.hidden || !document.hasFocus()) return;
        if (time - last > (meteorActive?33:65)) { draw(time); last = time; }
        frame = requestAnimationFrame(schedule);
      }
      function wake() { cancelAnimationFrame(frame); frame = 0; draw(performance.now()); if (!motionReduced && visible && !document.hidden && document.hasFocus()) frame = requestAnimationFrame(schedule); }
      redraw.current = wake;
      const size = () => { const w = element.clientWidth, h = element.clientHeight; if (!w || !h) return; renderer.setSize(w, h); camera.aspect = w / h; camera.updateProjectionMatrix(); if(overview){camera.position.copy(overviewPosition());orbit.target.copy(center);orbit.update();} draw(); };
      const resize = new ResizeObserver(size); resize.observe(element);
      const intersection = new IntersectionObserver(entries => { visible = entries[0].isIntersecting; wake(); }); intersection.observe(element);
      const reducedChanged = () => { motionReduced = nodeIds.length>80 || reduce.matches || document.documentElement.dataset.task031Motion === 'reduce' || document.documentElement.dataset.modelBusy === 'true'; wake(); };
      reduce.addEventListener('change', reducedChanged);
      const theme = new MutationObserver(reducedChanged); theme.observe(document.documentElement, { attributes: true, attributeFilter: ['data-task031-motion','data-model-busy'] });
      const stopTransition = () => { cancelAnimationFrame(transition); transition = 0; };
      function moveCamera(target: import('three').Vector3, position: import('three').Vector3) {
        stopTransition();
        if(motionReduced){orbit.target.copy(target);camera.position.copy(position);orbit.update();draw();return;}
        const originTarget=orbit.target.clone(), originPosition=camera.position.clone(), start=performance.now();
        const step=(now:number)=>{if(disposed)return;const t=Math.min(1,(now-start)/640), ease=t*t*(3-2*t);orbit.target.lerpVectors(originTarget,target,ease);camera.position.lerpVectors(originPosition,position,ease);orbit.update();draw(now);if(t<1)transition=requestAnimationFrame(step);};
        transition=requestAnimationFrame(step);
      }
      orbit.addEventListener('start',stopTransition);
      const orbitChanged = () => {const offset=orbit.target.clone().sub(center);if(offset.length()>extent*1.5){const bounded=center.clone().add(offset.setLength(extent*1.5));camera.position.add(bounded.clone().sub(orbit.target));orbit.target.copy(bounded);}draw();};
      orbit.addEventListener('change', orbitChanged); document.addEventListener('visibilitychange', wake);window.addEventListener('focus',wake);window.addEventListener('blur',wake);
      let down = { x: 0, y: 0 };
      const pointerDown = (event: PointerEvent) => { element.focus({preventScroll:true}); overview=false; down = { x: event.clientX, y: event.clientY }; };
      const pointerUp = (event: PointerEvent) => {
        if (Math.hypot(event.clientX - down.x, event.clientY - down.y) > 5) return;
        const rect = renderer.domElement.getBoundingClientRect(), ray = new T.Raycaster();
        ray.setFromCamera(new T.Vector2((event.clientX - rect.left) / rect.width * 2 - 1, -(event.clientY - rect.top) / rect.height * 2 + 1), camera);
        const hit = ray.intersectObjects(meshes, false)[0]; if (hit) current.current.onSelect(hit.object.userData.id as string); else current.current.onClear?.();
      };
      const pointerMove=(event:PointerEvent)=>{if(event.buttons)return;const rect=renderer.domElement.getBoundingClientRect(),ray=new T.Raycaster();ray.setFromCamera(new T.Vector2((event.clientX-rect.left)/rect.width*2-1,-(event.clientY-rect.top)/rect.height*2+1),camera);const hit=ray.intersectObjects(meshes,false)[0];hovered.current=hit?.object.userData.id as string|undefined;renderer.domElement.style.cursor=hit?'pointer':'grab';draw();};
      const pointerLeave=()=>{hovered.current=undefined;draw();};
      renderer.domElement.addEventListener('pointermove',pointerMove);renderer.domElement.addEventListener('pointerleave',pointerLeave);
      renderer.domElement.addEventListener('pointerdown', pointerDown); renderer.domElement.addEventListener('pointerup', pointerUp);
      const contextLost = (e: Event) => { e.preventDefault(); cancelAnimationFrame(frame); setFailed(true); };
      renderer.domElement.addEventListener('webglcontextlost', contextLost);
      const inspect=()=>{
        const rect=(el:Element)=>{const r=el.getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height};};
        const ancestors=[];let ancestor:HTMLElement|null=renderer.domElement.parentElement;
        while(ancestor){const style=getComputedStyle(ancestor);ancestors.push({tag:ancestor.tagName,className:ancestor.className,rect:rect(ancestor),display:style.display,maxWidth:style.maxWidth,padding:style.padding,overflow:style.overflow});ancestor=ancestor.parentElement;}
        return {build:'living-cosmos-r1',viewport:[innerWidth,innerHeight],canvas:rect(renderer.domElement),parent:rect(element!),scroll:[document.documentElement.scrollWidth,document.documentElement.scrollHeight],ancestors,nodes:nodeIds.length,edges:renderRelations.length,reduced:motionReduced,osReduced:reduce.matches,appReduced:document.documentElement.dataset.task031Motion==='reduce',camera:camera.position.toArray(),target:orbit.target.toArray(),positions:[...positions].map(([id,world])=>{const q=new T.Vector3(...world).project(camera);return {id,world,screen:[(q.x*.5+.5)*innerWidth,(-q.y*.5+.5)*innerHeight,q.z]};})};
      };
      controls.current = {
        inspect(){return JSON.stringify(inspect());},
        view(axis){overview=false;moveCamera(center,center.clone().add(new T.Vector3(...(axis==='front'?[0,0,1]:axis==='side'?[1,0,0]:[0,1,.001]) as [number,number,number]).normalize().multiplyScalar(fitDistance())));},
        async measure() {
          const durations:number[]=[], intervals:number[]=[]; let previous=performance.now();
          for(let i=0;i<90&&!disposed;i++) {
            await new Promise<void>(resolve=>requestAnimationFrame(()=>resolve()));
            const start=performance.now(); intervals.push(start-previous);previous=start;
            draw(start); renderer.getContext().finish(); durations.push(performance.now()-start);
          }
          const percentile=(a:number[],q:number)=>a.slice().sort((x,y)=>x-y)[Math.floor((a.length-1)*q)]?.toFixed(2);
          const state=inspect();
          return JSON.stringify({build:state.build,viewport:state.viewport,canvas:state.canvas,nodes:state.nodes,edges:state.edges,reduced:state.reduced,samples:durations.length,frameWorkMedianMs:percentile(durations,.5),frameWorkP95Ms:percentile(durations,.95),rafMedianMs:percentile(intervals,.5),drawCalls:renderer.info.render.calls,triangles:renderer.info.render.triangles,geometries:renderer.info.memory.geometries});
        },
        zoom(factor) { overview=false; stopTransition(); const offset = camera.position.clone().sub(orbit.target); offset.setLength(Math.max(orbit.minDistance, Math.min(orbit.maxDistance, offset.length() * factor))); camera.position.copy(orbit.target).add(offset); orbit.update(); draw(); },
        rotate(x, y) { overview=false; stopTransition(); const spherical = new T.Spherical().setFromVector3(camera.position.clone().sub(orbit.target)); spherical.theta += x; spherical.phi = Math.max(.35, Math.min(Math.PI - .35, spherical.phi + y)); camera.position.copy(orbit.target).add(new T.Vector3().setFromSpherical(spherical)); orbit.update(); draw(); },
        reset() { overview=true; moveCamera(center,overviewPosition()); },
        focus(id) { if(!id){overview=true;moveCamera(center,overviewPosition());return;}overview=false; const point=positions.get(id);if(point){const target=new T.Vector3(...point);const offset=camera.position.clone().sub(orbit.target).setLength(Math.max(14,extent*2.3));moveCamera(target,target.clone().add(offset));}draw(); },
      };
      if(!cameraState.current && current.current.selected)controls.current.focus(current.current.selected);
      size(); wake();
      cleanup = () => {
        cameraState.current={position:camera.position.toArray(),target:orbit.target.toArray()};
        cancelAnimationFrame(frame); stopTransition(); orbit.removeEventListener('start',stopTransition); controls.current = null; redraw.current = null; resize.disconnect(); intersection.disconnect(); theme.disconnect(); reduce.removeEventListener('change', reducedChanged); document.removeEventListener('visibilitychange', wake);
        orbit.removeEventListener('change', orbitChanged);window.removeEventListener('focus',wake);window.removeEventListener('blur',wake); orbit.dispose(); renderer.domElement.removeEventListener('pointermove',pointerMove);renderer.domElement.removeEventListener('pointerleave',pointerLeave); renderer.domElement.removeEventListener('pointerdown', pointerDown); renderer.domElement.removeEventListener('pointerup', pointerUp); renderer.domElement.removeEventListener('webglcontextlost', contextLost);
        cosmos.dispose();
        scene.traverse(object => { if ('geometry' in object) (object.geometry as { dispose(): void }).dispose(); if ('material' in object) { const materials = Array.isArray(object.material) ? object.material : [object.material]; materials.forEach(material => (material as { dispose(): void }).dispose()); } });
        celestial.dispose();
        haloTexture.dispose();
        renderer.dispose(); renderer.domElement.remove();
      };
    }).catch(() => { if (!disposed) setFailed(true); });
    return () => { disposed = true; cleanup(); };
  }, [nodeIds, renderRelations, visualKinds]);
  const zh = locale === 'zh-CN';
  const counts = getMessages(locale).spaceCounts;
  const tools=<>{toolsExtra}<div className="living-finder"><label>{zh?'寻找节点':'Find a node'}<input type="search" value={query} onChange={e=>setQuery(e.target.value)} placeholder={zh?'搜索你留下的理解':'Search your understandings'}/></label><span>{formatCount(locale, nodes.length, counts.nodes)} · {formatCount(locale, relations.length, counts.connections)}</span><div className="living-search-results">{nodes.filter(n=>(n.statement+' '+n.title).toLocaleLowerCase().includes(query.toLocaleLowerCase())).map(n=><button key={n.id} onClick={()=>{onSelect(n.id);onToolsClose();setQuery('');}}>{n.statement}</button>)}</div></div>
    <div className="living-camera-controls"><p>{zh?'拖动旋转 · 右键拖动平移 · 滚轮缩放 · M 打开菜单 · Home 查看全貌':'Drag to orbit · Right-drag to pan · Scroll to zoom · M menu · Home overview'}</p><button onClick={()=>{controls.current?.reset();onToolsClose();}}>{zh?'查看全貌':'Show all'}</button><button onClick={()=>controls.current?.zoom(.85)}>{zh?'放大':'Zoom in'}</button><button onClick={()=>controls.current?.zoom(1.18)}>{zh?'缩小':'Zoom out'}</button></div>
    {qa&&<details><summary>Task052 FIX · QA diagnostics</summary>{(['front','side','top'] as const).map(axis=><button key={axis} onClick={()=>{controls.current?.view(axis);onToolsClose();}}>QA · {axis}</button>)}<button onClick={()=>setMeasurement(controls.current?.inspect()??'Not ready')}>QA · Runtime dimensions</button><button onClick={()=>{setMeasurement('Measuring…');void controls.current?.measure().then(setMeasurement);}}>QA · Measure 90 frames</button><output aria-label="QA measurements">{measurement}</output></details>}</>;
  return <div className="living-viewport">
    {immersive?toolsOpen&&<SpaceLayer locale={locale} title={zh?'空间菜单':'Space menu'} onClose={onToolsDismiss??onToolsClose} className="space-menu">{tools}</SpaceLayer>:<details className="living-tools"><summary>{zh?'寻找与导航':'Find and navigate'}</summary>{tools}</details>}
    {qa&&inspectionOpen&&<SpaceLayer locale={locale} title="Task052 FIX · Runtime QA" onClose={()=>setInspectionOpen(false)}><output aria-label="QA measurements">{measurement}</output></SpaceLayer>}
    {failed && <p role="status">{zh ? '此设备暂时无法显示3D。以下文字节点保留完整内容和操作。' : '3D is unavailable on this device. The text nodes retain all content and actions.'}</p>}
    <div ref={host} className={`living-self__stage${failed ? ' living-self__stage--fallback' : ''}`} tabIndex={0} role="group" aria-label={zh ? '我的三维空间。方向键旋转，加减键缩放，Home回到正面。' : 'My 3D space. Arrow keys rotate, plus and minus zoom, Home faces forward.'}
      onKeyDown={e => { if(e.key==='Escape'){onClear?.();return;} const c = controls.current; if (!c || e.target !== e.currentTarget) return; const actions: Record<string, () => void> = { ArrowLeft: () => c.rotate(-.16,0), ArrowRight: () => c.rotate(.16,0), ArrowUp: () => c.rotate(0,-.12), ArrowDown: () => c.rotate(0,.12), '+': () => c.zoom(.88), '=': () => c.zoom(.88), '-': () => c.zoom(1.14), Home: c.reset }; if (actions[e.key]) { e.preventDefault(); actions[e.key](); } }}>
      <div ref={labels} className="living-labels">{nodes.map((node, index) => <button key={node.id} data-node-index={index} type="button" className={`living-node living-node--${node.kind}`} aria-pressed={selected === node.id} onClick={() => onSelect(node.id)}><span>{node.status}</span><strong>{node.title}</strong></button>)}</div>
      {!nodes.length && <p className="living-space-empty">{emptyLabel ?? (zh ? '这个空间，从你愿意分享的第一件事开始。' : 'This space begins with something you choose to share.')}</p>}
    </div>
  </div>;
}
