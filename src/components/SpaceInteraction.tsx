import { createContext, useCallback, useContext, useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import type { Locale } from '../i18n';

type Draft = { dirty: () => boolean; discard: () => void };
type Interaction = { request: (action: () => void) => void; register: (id: symbol, draft: Draft) => () => void };
const Context = createContext<Interaction>({request: action => action(), register: () => () => {}});
export const useSpaceInteraction = () => useContext(Context);

/** Navigation never grants write authority. Unsaved edits can only be explicitly discarded
 * or returned to their original editor, whose own Save/Authorize semantics remain intact. */
export function SpaceInteraction({locale, children}: {locale: Locale; children: ReactNode}) {
  const drafts = useRef(new Map<symbol, Draft>());
  const discarding=useRef(false);
  const [pending, setPending] = useState<(() => void) | null>(null);
  const request = useCallback((action: () => void) => {
    if (!discarding.current && [...drafts.current.values()].some(d => d.dirty())) setPending(() => action);
    else action();
  }, []);
  const register = useCallback((id: symbol, draft: Draft) => { drafts.current.set(id, draft); return () => { drafts.current.delete(id); }; }, []);
  const zh=locale==='zh-CN';
  return <Context.Provider value={{request,register}}>{children}{pending && <SpaceLayer locale={locale} title={zh?'保留未保存的修改？':'Keep your unsaved changes?'} onClose={()=>setPending(null)} guard={false} className="space-draft-dialog">
    <p>{zh?'修改尚未保存。可以回到编辑器明确保存，或放弃本次草稿。不会自动授权长期理解。':'Changes are not saved. Return to the editor to save explicitly, or discard this draft. Long-term understanding is never automatically authorized.'}</p>
    <button onClick={()=>setPending(null)}>{zh?'继续编辑 / 返回保存':'Continue editing / return to save'}</button>
    <button onClick={()=>{const action=pending;for(const d of drafts.current.values())d.discard();setPending(null);discarding.current=true;try{action();}finally{discarding.current=false;}}}>{zh?'放弃草稿并返回':'Discard draft and return'}</button>
  </SpaceLayer>}</Context.Provider>;
}

export function useSpaceDraft(dirty: boolean, discard: () => void) {
  const {register}=useSpaceInteraction();const state=useRef({dirty,discard});useLayoutEffect(()=>{state.current={dirty,discard};});
  useEffect(()=>register(Symbol('draft'),{dirty:()=>state.current.dirty,discard:()=>state.current.discard()}),[register]);
}

/** Every overlay has a sticky escape route. Escape closes only its innermost disclosure
 * before closing the layer; native select first gets a chance to dismiss its popup. */
export function SpaceLayer({locale,title,onClose,onBack,children,className='',guard=true,trackDrafts=false}: {locale:Locale;title:string;onClose:()=>void;onBack?:()=>void;children:ReactNode;className?:string;guard?:boolean;trackDrafts?:boolean}) {
  const ref=useRef<HTMLElement>(null), baselines=useRef(new Map<HTMLInputElement|HTMLTextAreaElement,string>());
  const callbacks=useRef({onClose,onBack,guard});useLayoutEffect(()=>{callbacks.current={onClose,onBack,guard};});
  const {request,register}=useSpaceInteraction();const zh=locale==='zh-CN';
  const leave=useCallback((action:()=>void)=>{if(callbacks.current.guard)request(action);else action();},[request]);
  useEffect(()=>{
    const previous=document.activeElement as HTMLElement|null;const lower=[...document.querySelectorAll<HTMLElement>('[data-space-layer]')].filter(el=>el!==ref.current&&!el.hasAttribute('inert'));lower.forEach(el=>el.setAttribute('inert',''));ref.current?.focus();
    const key=(e:KeyboardEvent)=>{
      const layers=[...document.querySelectorAll('[data-space-layer]')];if(layers[layers.length-1]!==ref.current)return;
      if(e.key==='Escape'){
        e.preventDefault();e.stopImmediatePropagation();
        if(e.target instanceof HTMLSelectElement){e.target.blur();ref.current?.focus();return;}
        const open=(e.target instanceof Element?e.target.closest('details[open]'):null) as HTMLDetailsElement|null;
        const disclosure=open??[...ref.current!.querySelectorAll<HTMLDetailsElement>('details[open]')].slice(-1)[0];
        if(disclosure)leave(()=>{disclosure.open=false;disclosure.querySelector<HTMLElement>('summary')?.focus();});
        else leave(callbacks.current.onBack??callbacks.current.onClose);
      }
      if(e.key==='Tab'){
        const items=[...ref.current!.querySelectorAll<HTMLElement>('button:not(:disabled),input:not(:disabled),textarea:not(:disabled),select:not(:disabled),summary,[tabindex="0"]')].filter(x=>x.getClientRects().length);
        const first=items[0],last=items[items.length-1];if(!first)return;
        const outside = !ref.current?.contains(document.activeElement);
        if(e.shiftKey&&(outside||document.activeElement===first||document.activeElement===ref.current)){e.preventDefault();last?.focus();}
        else if(!e.shiftKey&&(outside||document.activeElement===last||document.activeElement===ref.current)){e.preventDefault();first.focus();}
      }
    };
    window.addEventListener('keydown',key,true);
    return()=>{
      lower.forEach(el=>el.removeAttribute('inert'));
      window.removeEventListener('keydown',key,true);
      const lowerLayer = lower.filter(el => el.isConnected && !el.closest('[inert],[hidden]')).slice(-1)[0];
      const returnToPrevious = previous?.isConnected && previous !== document.body &&
        !previous.closest('[inert],[hidden]') && (!lowerLayer || lowerLayer.contains(previous));
      const stage = [...document.querySelectorAll<HTMLElement>('.living-self__stage')].find(el => !el.closest('[inert],[hidden]'));
      (returnToPrevious ? previous : lowerLayer ?? stage)?.focus({preventScroll: true});
    };
  },[leave]);
  useEffect(()=>register(Symbol('legacy-editor'),{dirty:()=>trackDrafts&&[...baselines.current].some(([el,value])=>el.isConnected&&el.value!==value),discard:()=>baselines.current.clear()}),[register,trackDrafts]);
  return <section ref={ref} tabIndex={-1} role="dialog" aria-modal="true" aria-label={title} data-space-layer className={`space-layer ${className}`} onFocusCapture={e=>{
    if(trackDrafts&&(e.target instanceof HTMLTextAreaElement||e.target instanceof HTMLInputElement&&['text','date'].includes(e.target.type))&&!baselines.current.has(e.target))baselines.current.set(e.target,e.target.value);
  }}>
    <header className="space-layer__header"><button onClick={()=>leave(onBack??onClose)}>{zh?'← 返回上一级':'← Back'}</button><strong>{title}</strong><button aria-label={zh?'关闭并返回空间':'Close and return to space'} onClick={()=>leave(onClose)}>×</button></header>
    <div className="space-layer__content">{children}</div>
  </section>;
}
