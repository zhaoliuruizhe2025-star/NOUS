import { lazy, Suspense, createContext, useCallback, useContext, useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore, type ReactNode } from 'react';
import { createPortal } from 'react-dom';
import type { Locale } from '../i18n';
import { getMessages } from '../i18n';
import type { LivingTarget } from '../app/living_self';
import type { StoryWorkspace } from '../app/story_calibration';
import { LivingSelfSpace } from './LivingSelfSpace';
import { GroundedReflection } from './GroundedReflection';
import { DiscoverySourceReview } from './DiscoverySourceReview';
import { experienceReviewCopy } from './experience_review_copy';
import { SelfModelReview } from './SelfModelReview';
import { LifePaths } from './LifePaths';
import { DecisionHistory } from './DecisionHistory';
import { RecordRecall } from './RecordRecall';
import type { RecallTarget } from '../app/record_recall';
import './record_recall.css';
import type { ReflectionAnchor } from '../app/grounded_reflection';
import { canPublishPhilosophy, interactionBoundary } from '../app/interaction_boundary';
import { SpaceInteraction, SpaceLayer, useSpaceInteraction } from './SpaceInteraction';

const AmbientQuote = lazy(() => import('./AmbientQuote').then(module => ({default: module.AmbientQuote})));

type View = LivingTarget | 'menu' | 'time' | 'reflection' | 'discovery-sources';
type ReflectionMode = 'mirror' | 'philosophy';
const Navigation=createContext<{active:boolean;view:View|null;open:(view:View)=>void;openReflection:(anchor:ReflectionAnchor|undefined,mode:ReflectionMode)=>void;openSource:(sourceId:string)=>void;openModel:(versionId?:string)=>void;back:()=>void;close:()=>void}>({active:true,view:null,open:()=>{},openReflection:()=>{},openSource:()=>{},openModel:()=>{},back:()=>{},close:()=>{}});
export const useSpaceNavigation=()=>useContext(Navigation);
type SpaceProps = {active?:boolean;locale:Locale;portrait:StoryWorkspace|null;onExit:()=>void;
  renderPanel:(view:LivingTarget|'time',sourceId?:string, recall?:RecallTarget)=>ReactNode;initialView?:LivingTarget;initialSourceId?:string};
export function ImmersiveSpace(props:SpaceProps){
  return createPortal(<SpaceInteraction locale={props.locale}><SpaceSession {...props}/></SpaceInteraction>,document.body);
}
function SpaceSession({active=true,locale,portrait,onExit,renderPanel,initialView,initialSourceId}:SpaceProps){
  const [navigationStack, setNavigationStack] = useState<View[] | null>(null);
  const stack = navigationStack ?? (initialView ? [initialView] : []);
  const view = active ? stack[stack.length - 1] ?? null : null;
  const timeOpen = active && stack.includes('time');
  const boundary = useSyncExternalStore(interactionBoundary.subscribe, interactionBoundary.get, interactionBoundary.get);
  const {request} = useSpaceInteraction();
  const zh = locale === 'zh-CN';
  const session = useRef<HTMLDivElement>(null);
  const timeOpener = useRef<HTMLElement>(undefined);
  const rememberTimeOpener = useCallback(() => {
    const focused = document.activeElement;
    if (focused instanceof HTMLElement && focused.closest('.time-lens-layer')) timeOpener.current = focused;
  }, []);
  const setStack = useCallback((update: (stack: View[]) => View[]) => {
    setNavigationStack(current => update(current ?? (initialView ? [initialView] : [])));
  }, [initialView]);
  const [reflectionAnchor,setReflectionAnchor]=useState<ReflectionAnchor>();
  const [reflectionMode,setReflectionMode]=useState<ReflectionMode>('mirror');
  // An explicit unscoped opening clears the entry source for this visit.
  const [sourceOverride,setSourceId]=useState<string | null | undefined>(null);
  const sourceId = sourceOverride === null ? initialSourceId : sourceOverride;
  const [lifePathsOpen, setLifePathsOpen] = useState(false);
  const { lifePaths, recordRecall } = getMessages(locale);
  const [recalled, setRecalled] = useState<RecallTarget>();
  const recallOpener = useRef<HTMLButtonElement>(null);
  const openRecalled = (target: RecallTarget, opener: HTMLButtonElement) => request(() => {
    recallOpener.current = opener;
    setRecalled(target);
  });
  const [modelVersionId, setModelVersionId] = useState<string>();
  const inspectedVersion = timeOpen && view === 'model' ? modelVersionId : undefined;
  const pauseTimeReview = timeOpen && !canPublishPhilosophy(boundary) &&
    (view === 'understandings' || view === 'model' && !inspectedVersion);
  const exit = () => request(() => {
    setNavigationStack(null);
    setReflectionAnchor(undefined);
    setSourceId(null);
    setLifePathsOpen(false);
    setRecalled(undefined);
    setModelVersionId(undefined);
    onExit();
  });
  const open=useCallback((next:View)=>request(()=>{rememberTimeOpener();if(next==='saved')setSourceId(undefined);if(next==='model')setModelVersionId(undefined);setStack(s=>s[s.length-1]===next?s:[...s,next]);}),[request,setStack,rememberTimeOpener]);
  const openSource=useCallback((id:string)=>request(()=>{rememberTimeOpener();setSourceId(id);setStack(s=>[...s,'saved']);}),[request,setStack,rememberTimeOpener]);
  const openReflection=useCallback((anchor:ReflectionAnchor|undefined,mode:ReflectionMode)=>request(()=>{setReflectionAnchor(anchor);setReflectionMode(mode);setStack(s=>[...s,'reflection']);}),[request,setStack]);
  const openModel = useCallback((versionId?: string) => request(() => {
    rememberTimeOpener();
    setModelVersionId(versionId);
    setStack(stack => [...stack, 'model']);
  }), [request, setStack, rememberTimeOpener]);
  const openDiscoverySources = useCallback(() => open('discovery-sources'), [open]);
  const openMirrorFromReview = useCallback(() => request(() => {
    setReflectionAnchor(undefined);
    setReflectionMode('mirror');
    setStack(current => {
      const previous = current.slice(0, -1);
      return previous[previous.length - 1] === 'reflection' ? previous : [...previous, 'reflection'];
    });
  }), [request, setStack]);
  const openCandidates = useCallback(() => open('understandings'), [open]);
  const back=useCallback(()=>request(()=>{setLifePathsOpen(false);setStack(s=>s.slice(0,-1));}),[request,setStack]);
  const close=useCallback(()=>request(()=>{setLifePathsOpen(false);setStack(()=>[]);}),[request,setStack]);
  useEffect(() => {
    if (!timeOpen) timeOpener.current = undefined;
    if (view !== 'time' || !timeOpener.current) return;
    const opener = timeOpener.current;
    timeOpener.current = undefined;
    const restore = () => {
      const layer = session.current?.querySelector<HTMLElement>('.time-lens-layer:not([inert])');
      if (!layer) return;
      const target = layer.contains(opener) ? opener : layer.querySelector('select') ?? layer;
      target.focus({preventScroll: true});
    };
    restore();
    // Retry after WebView2 clears focus from the removed child dialog.
    const retry = window.setTimeout(() => {
      if (document.activeElement === document.body) restore();
    }, 0);
    return () => window.clearTimeout(retry);
  }, [timeOpen, view]);
  useEffect(() => {
    if (recalled || !recallOpener.current) return;
    const opener = recallOpener.current;
    recallOpener.current = null;
    if (view !== 'saved') return;
    const restore = () => {
      const search = session.current?.querySelector<HTMLElement>('.record-recall');
      if (!search || search.closest('[inert]')) return;
      (search.contains(opener) ? opener : search.querySelector('input'))?.focus({preventScroll: true});
    };
    restore();
    const retry = window.setTimeout(() => {
      if (document.activeElement === document.body) restore();
    }, 0);
    return () => window.clearTimeout(retry);
  }, [recalled, view]);
  useLayoutEffect(() => {
    if (!active) return;
    const oldOverflow = document.body.style.overflow;
    document.body.style.overflow = 'hidden';
    const stage = session.current?.querySelector<HTMLElement>('.living-self__stage');
    (stage ?? session.current)?.focus({preventScroll: true});
    return () => { document.body.style.overflow = oldOverflow; };
  }, [active]);
  useEffect(()=>{
    if (!active) return;
    const key=(e:KeyboardEvent)=>{if(document.querySelector('[data-space-layer]'))return;if(e.key==='m'||e.key==='M'||e.key==='/'||e.ctrlKey&&e.key==='f'){e.preventDefault();open('menu');}};
    window.addEventListener('keydown',key);return()=>window.removeEventListener('keydown',key);
  },[active,open]);
  return <Navigation.Provider value={{active,view,open,openReflection,openSource,openModel,back,close}}><div ref={session} role="region" aria-label={zh ? '我的空间' : 'Living Space'} tabIndex={-1}
      hidden={!active} inert={!active} className="immersive-space-session" data-build="living-cosmos-r1">
    <LivingSelfSpace locale={locale} portrait={portrait} onOpen={open}/>
    <Suspense fallback={null}><AmbientQuote locale={locale} active={active}/></Suspense>
    <div className="space-minimal-nav"><button aria-label={zh?'退出空间':'Leave space'} onClick={exit}>←</button><button aria-label={zh?'空间菜单、搜索与时间回看 (M)':'Space menu, search and time (M)'} onClick={()=>open('menu')}>☰</button></div>
    {timeOpen && <SpaceLayer key="time" locale={locale} title={zh ? '回看过去的记录' : 'Explore past records'}
      className="time-lens-layer" onBack={back} onClose={close}>
      {renderPanel('time')}
    </SpaceLayer>}
    {view && view !== 'menu' && view !== 'time' && <SpaceLayer key={view} locale={locale}
      title={view === 'reflection' ? (reflectionMode === 'mirror' ? 'Mind Mirror' : (zh ? '哲学探索' : 'Philosophy')) :
        view === 'discovery-sources' ? experienceReviewCopy[locale].title :
        inspectedVersion ? (zh ? '自我模型版本' : 'Self Model version') :
        view === 'saved' ? (zh ? '我的记录' : 'My records') : (zh ? '待确认的内容' : 'For your review')}
      onBack={back} onClose={() => request(() => {
        setLifePathsOpen(false);
        setStack(() => []);
        if (!timeOpen && !(reflectionAnchor && stack.includes('reflection')) && !(view === 'saved' && sourceId)) {
          window.dispatchEvent(new Event('nous-space-dismiss'));
        }
      })} trackDrafts={!inspectedVersion && view !== 'reflection' && view !== 'discovery-sources'}>
      {view === 'saved' && !sourceId && <RecordRecall locale={locale} copy={recordRecall} onOpen={openRecalled} />}
      {view === 'saved' && <button type="button" onClick={() => request(() => setLifePathsOpen(true))}>{lifePaths.open}</button>}
      {view === 'saved' && !sourceId && <DecisionHistory locale={locale} />}
      {view === 'reflection' ? <GroundedReflection locale={locale} anchor={reflectionAnchor} mode={reflectionMode}
        onReviewSource={id => openSource(id ?? reflectionAnchor?.sourceId ?? '')} onReviewModel={openModel}
        onReviewDiscoverySources={openDiscoverySources} onReviewCandidates={openCandidates}/> :
        view === 'discovery-sources' ? <DiscoverySourceReview locale={locale} onOpenMirror={openMirrorFromReview}/> :
        inspectedVersion ? <SelfModelReview locale={locale} focusVersionId={inspectedVersion} inspectOnly onReviewSource={openSource}/> :
        pauseTimeReview ? <p>{zh ? '暂定理解的核对已暂停。' : 'Review of provisional interpretations is paused.'}</p> :
        renderPanel(view, view === 'saved' ? sourceId : view === 'model' ? modelVersionId : undefined)}
    </SpaceLayer>}
    {view === 'saved' && recalled && <SpaceLayer locale={locale} title={recordRecall.kinds[recalled.kind]}
      className="record-recall-source" onBack={() => setRecalled(undefined)}
      onClose={() => { setRecalled(undefined); close(); }} trackDrafts>
      {recalled.kind === 'decision' || recalled.kind === 'outcome'
        ? <DecisionHistory locale={locale} focus={recalled} />
        : renderPanel('saved', undefined, recalled)}
    </SpaceLayer>}
    {view === 'saved' && lifePathsOpen && <SpaceLayer locale={locale} title={lifePaths.title} className="life-paths-layer"
      onClose={() => setLifePathsOpen(false)}>
      <LifePaths locale={locale} />
    </SpaceLayer>}
  </div></Navigation.Provider>;
}
