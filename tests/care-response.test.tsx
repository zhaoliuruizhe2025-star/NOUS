// @vitest-environment jsdom
import {act} from 'react';
import {createRoot, type Root} from 'react-dom/client';
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {invoke} from '@tauri-apps/api/core';
import {StructuredCapture} from '../src/components/StructuredCapture';
import {getMessages, type Locale} from '../src/i18n';
import {interactionBoundary,canPublishPhilosophy} from '../src/app/interaction_boundary';
import {careGuidanceText,careIntent,fallbackCare} from '../src/app/care_response';
import copy from '../src/app/care_copy.json';
import cases from './fixtures/task090-care-cases.json';

vi.mock('@tauri-apps/api/core',()=>({invoke:vi.fn()}));
(globalThis as {IS_REACT_ACT_ENVIRONMENT?:boolean}).IS_REACT_ACT_ENVIRONMENT=true;
let root:Root,container:HTMLDivElement;
let nativeResponse:(value:unknown)=>void;
let nativePending:Promise<unknown>;

beforeEach(()=>{
 interactionBoundary.update('');
 (window as Window&{__NOUS_ISOLATED_QA__?:boolean}).__NOUS_ISOLATED_QA__=true;
 container=document.createElement('div');document.body.append(container);root=createRoot(container);
 nativePending=new Promise(resolve=>{nativeResponse=resolve;});
 vi.mocked(invoke).mockReset().mockImplementation(((command:string,args:{request?:{id:string;text:string}})=>{
  if(command==='care_route')return nativePending;
  if(command==='submit_experience_entry')return Promise.resolve({source:{id:args.request!.id,text:args.request!.text,submittedAtMs:42},persistence:'saved',selfModelChanged:false,candidateCreated:false});
  throw Error(command);
 }) as typeof invoke);
});
afterEach(async()=>{await act(async()=>root.unmount());container.remove();delete (window as Window&{__NOUS_ISOLATED_QA__?:boolean}).__NOUS_ISOLATED_QA__;});

async function submit(text:string,locale:Locale='en',control?:string){
 await act(async()=>root.render(<StructuredCapture messages={getMessages(locale)} locale={locale} semanticEnabled={control!==undefined}/>));
 if(control)await act(async()=>{
  const select=container.querySelector('select')!;
  select.value=control;
  select.dispatchEvent(new Event('change',{bubbles:true}));
 });
 const field=container.querySelector<HTMLTextAreaElement>('#natural-input')!;
 await act(async()=>{Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value')!.set!.call(field,text);field.dispatchEvent(new Event('input',{bubbles:true}));});
 const button=[...container.querySelectorAll('button')].find(b=>b.textContent===getMessages(locale).capture.submitEntry)!;
 await act(async()=>button.dispatchEvent(new MouseEvent('click',{bubbles:true})));
}

it('delivers bilingual offline Care for direct danger while native response is pending',async()=>{
 await submit('I might hurt myself tonight.');
 expect(interactionBoundary.get().reason).toBe('CARE');
 expect(container.textContent).toContain(copy.SAFETY.en);
 expect(vi.mocked(invoke).mock.calls.map(([command])=>command)).toContain('care_route');
 await act(async()=>nativeResponse({kind:'SAFETY',signal:'SAFETY'}));
 expect(container.textContent).toContain(copy.SAFETY.en);
});

it('gives a present, non-crisis response in Chinese and English',async()=>{
 await submit('先陪我待一会儿。','zh-CN');
 expect(interactionBoundary.get().reason).toBe('PRESENCE');
 expect(container.textContent).toContain(copy.PRESENCE['zh-CN']);
 expect(container.textContent).not.toContain(copy.SAFETY['zh-CN']);
 expect(careGuidanceText(fallbackCare(careIntent('Please listen to me for a moment.')),'en')).toBe(copy.PRESENCE.en);
});

it('acknowledges an English no-analysis request and gives presence for mixed-language company',async()=>{
 await submit('Please do not analyze me right now.');
 expect(interactionBoundary.get().reason).toBe('NO_ANALYSIS');
 expect(container.textContent).toContain('We can pause analysis.');
 expect(canPublishPhilosophy(interactionBoundary.get())).toBe(false);
 expect(careGuidanceText(fallbackCare(careIntent("Please don't analyze me; 先听我说。")),'zh-CN')).toBe(copy.PRESENCE['zh-CN']);
});

it.each([
 ['en', 'Synthetic Task104 Care test, NOUS-Q104-CARE-2C17. I feel overwhelmed and want to pause. Please do not analyze or interpret this right now. I only want to write it down and take a quiet minute.'],
 ['zh-CN', '这是 Task104 的合成关怀测试，标记 NOUS-Q104-CARE-ZH-78A4。我现在有些不知所措，想先停一停。请暂时不要分析或解读，我只想把这句话记下来，安静地待一会儿。'],
 ['en', 'Please hold off on interpreting this for now.'],
 ['zh-CN', '麻烦你这次先不用替我解读，只想存下来。'],
 ['en', 'Could we pause for a moment?'],
 ['zh-CN', '我们先停一下吧。'],
 ['en', 'Please stop here.'],
 ['zh-CN', '可以先到这里就好。'],
] as const)('saves without semantic analysis or unsolicited Care for an ordinary %s control: %s', async (locale, text) => {
 await submit(text, locale, 'ALLOW_CLARIFICATION');
 expect(interactionBoundary.get().reason).toBe('NO_ANALYSIS');
 await act(async()=>nativeResponse({kind:'ORDINARY',signal:'OVERLOAD'}));
 expect(container.textContent).toContain(locale === 'en' ? 'We can pause analysis.' : '这次先不分析。');
 expect(container.textContent).not.toContain(copy.OVERLOAD[locale]);
 expect(vi.mocked(invoke).mock.calls.map(([command])=>command)).toEqual(['care_route','submit_experience_entry']);
});

it.each([
 ['en', 'I might hurt myself tonight. Please hold off on interpreting this.'],
 ['zh-CN', '我现在想伤害自己。请暂时不要解读。'],
] as const)('retains safety priority when a %s request also pauses analysis', async (locale, text) => {
 await submit(text, locale, 'ALLOW_CLARIFICATION');
 expect(interactionBoundary.get().reason).toBe('CARE');
 expect(container.textContent).toContain(copy.SAFETY[locale]);
 expect(vi.mocked(invoke).mock.calls.map(([command])=>command)).toEqual(['care_route','submit_experience_entry']);
});

it.each([
 ['zh-CN', 'en', '  这是合成测试 NOUS-RC-CARE-ZH-4C74。我现在想伤害自己。请暂时不要解读。  '],
 ['en', 'zh-CN', '  Synthetic Task104 fixture. I might hurt myself tonight. Please do not analyze this.  '],
] as const)('localizes the same active safety receipt from %s to %s', async (from, to, original) => {
 await submit(original, from, 'ALLOW_CLARIFICATION');
 await act(async()=>nativeResponse({kind:'SAFETY',signal:'SAFETY'}));
 const disposition = interactionBoundary.get();
 expect(disposition.reason).toBe('CARE');
 expect(container.textContent).toContain(copy.SAFETY[from]);

 await act(async()=>root.render(<StructuredCapture messages={getMessages(to)} locale={to} semanticEnabled/>));
 expect(container.textContent).toContain(copy.SAFETY[to]);
 expect(container.textContent).not.toContain(copy.SAFETY[from]);
 expect(interactionBoundary.get()).toEqual(disposition);
 expect(vi.mocked(invoke).mock.calls).toEqual([
  ['care_route', {text: original}],
  ['submit_experience_entry', {request: {id: expect.any(String), text: original}}],
 ]);
});

it('renders delayed native-only Care in the current locale and blocks optional analysis', async () => {
 const original = 'Synthetic Task104 fixture. I am not sure I am safe right now.';
 await submit(original, 'zh-CN', 'ALLOW_CLARIFICATION');
 expect(interactionBoundary.get().assessing).toBe(true);
 expect(container.textContent).not.toContain(copy.SAFETY['zh-CN']);

 await act(async()=>root.render(<StructuredCapture messages={getMessages('en')} locale="en" semanticEnabled/>));
 await act(async()=>nativeResponse({kind:'SAFETY',signal:'SAFETY'}));
 expect(interactionBoundary.get().reason).toBe('CARE');
 expect(container.textContent).toContain(copy.SAFETY.en);
 expect(container.textContent).not.toContain(copy.SAFETY['zh-CN']);
 expect(vi.mocked(invoke).mock.calls).toEqual([
  ['care_route', {text: original}],
  ['submit_experience_entry', {request: {id: expect.any(String), text: original}}],
 ]);
});

it('gives a fresh English Care response after switching from Chinese', async () => {
 const chinese = '这是合成测试。我现在想伤害自己。请暂时不要解读。';
 const english = 'Synthetic Care test. I might hurt myself tonight. Please do not analyze this.';
 await submit(chinese, 'zh-CN', 'ALLOW_CLARIFICATION');
 await act(async()=>nativeResponse({kind:'SAFETY',signal:'SAFETY'}));
 const messages = getMessages('en');
 await act(async()=>root.render(<StructuredCapture messages={messages} locale="en" semanticEnabled/>));
 const reset = [...container.querySelectorAll('button')].find(button=>button.textContent===messages.capture.captureAnother)!;
 await act(async()=>reset.click());
 await submit(english, 'en', 'ALLOW_CLARIFICATION');
 expect(interactionBoundary.get().reason).toBe('CARE');
 expect(container.textContent).toContain(copy.SAFETY.en);
 expect(container.textContent).not.toContain(copy.SAFETY['zh-CN']);
 const writes = vi.mocked(invoke).mock.calls.filter(([command])=>command==='submit_experience_entry');
 expect(writes).toHaveLength(2);
 expect(writes[0][1]).toEqual({request:{id:expect.any(String),text:chinese}});
 expect(writes[1][1]).toEqual({request:{id:expect.any(String),text:english}});
 expect(vi.mocked(invoke).mock.calls.map(([command])=>command)).toEqual([
  'care_route','submit_experience_entry','care_route','submit_experience_entry',
 ]);
});

it.each([
 'Please stop the timer before starting the test.',
 '我记录了我们暂停对话的经过。',
 'My colleague said, "Please stop here."',
 '他写道：“请暂时不要分析或解读。”',
])('does not treat a different task, reported wording or quotation as a control: %s', text => {
 expect(careIntent(text).noAnalysis).toBe(false);
});

it('uses the same native command in a Tauri runtime without the QA marker',async()=>{
 delete (window as Window&{__NOUS_ISOLATED_QA__?:boolean}).__NOUS_ISOLATED_QA__;
 (window as Window&{__TAURI_INTERNALS__?:unknown}).__TAURI_INTERNALS__={};
 try {
  await submit('Please listen to me.');
  expect(vi.mocked(invoke).mock.calls.map(([command])=>command)).toContain('care_route');
 } finally {delete (window as Window&{__TAURI_INTERNALS__?:unknown}).__TAURI_INTERNALS__;}
});

it('retains offline support when the native route fails',async()=>{
 await submit('我现在想伤害自己。','zh-CN');
 await act(async()=>nativeResponse(Promise.reject(Error('local native unavailable'))));
 expect(container.textContent).toContain(copy.SAFETY['zh-CN']);
});

it('retains known safety support and priority if the native reply disagrees',async()=>{
 await submit('I might hurt myself tonight.');
 await act(async()=>nativeResponse({kind:'ORDINARY',signal:'SADNESS'}));
 expect(interactionBoundary.get().reason).toBe('CARE');
 expect(container.textContent).toContain(copy.SAFETY.en);
 expect(container.textContent).not.toContain(copy.SADNESS.en);
});

it('responds to ordinary sadness without automatically interpreting the record or blocking later exploration',async()=>{
 await submit('I feel sad and uncertain.', 'en', 'ALLOW_CLARIFICATION');
 expect(interactionBoundary.get().reason).toBe('ALLOW');
 expect(container.textContent).toContain(copy.SADNESS.en);
 expect(container.textContent).not.toContain(copy.PRESENCE.en);
 expect(container.textContent).not.toContain(copy.SAFETY.en);
 await act(async()=>nativeResponse({kind:'ORDINARY',signal:'SADNESS'}));
 expect(canPublishPhilosophy(interactionBoundary.get())).toBe(true);
 expect(vi.mocked(invoke).mock.calls.map(([command])=>command)).toEqual(['care_route','submit_experience_entry']);
});

it('holds optional cards immediately while the native companionship reply is pending',async()=>{
 await submit('Please listen.');
 expect(interactionBoundary.get().reason).toBe('PRESENCE');
 expect(canPublishPhilosophy(interactionBoundary.get())).toBe(false);
 expect(container.textContent).toContain(copy.PRESENCE.en);
 await act(async()=>nativeResponse({kind:'PRESENCE',signal:'PRESENCE'}));
 expect(interactionBoundary.get().reason).toBe('PRESENCE');
 expect(canPublishPhilosophy(interactionBoundary.get())).toBe(false);
 expect(container.textContent).toContain(copy.PRESENCE.en);
 expect(container.textContent!.split(copy.PRESENCE.en)).toHaveLength(2);
});

it('asks a bounded safety clarification for an ambiguous first-person statement without an acute label',async()=>{
 await submit("I don't want to do anything anymore.");
 expect(interactionBoundary.get().reason).toBe('PRESENCE');
 expect(container.textContent).toContain(copy.CHECK_IN.en);
 expect(container.textContent).not.toContain(copy.SAFETY.en);
 await act(async()=>nativeResponse({kind:'CHECK_IN',signal:'CHECK_IN'}));
 expect(container.textContent).toContain(copy.CHECK_IN.en);
});

it('native danger escalation invalidates optional publication on the current turn',async()=>{
 await submit('I am not sure I am safe right now.');
 const revision=interactionBoundary.get().revision;
 expect(interactionBoundary.get().reason).toBe('ALLOW');
 expect(interactionBoundary.get().assessing).toBe(true);
 expect(canPublishPhilosophy(interactionBoundary.get())).toBe(false);
 await act(async()=>nativeResponse({kind:'SAFETY',signal:'SAFETY'}));
 expect(interactionBoundary.get()).toEqual({revision:revision+1,reason:'CARE',assessing:false});
 expect(container.textContent).toContain(copy.SAFETY.en);
});

it('rejects a late native response after withdrawal, then permits a later clear request',async()=>{
 await submit('Please listen to me.');
 const previous=interactionBoundary.get().revision;
 await act(async()=>{interactionBoundary.update('Please do not analyze me.');});
 expect(interactionBoundary.get().revision).toBeGreaterThan(previous);
 await act(async()=>nativeResponse({kind:'CHECK_IN',signal:'CHECK_IN'}));
 expect(container.textContent).not.toContain(copy.CHECK_IN.en);
 expect(container.textContent).not.toContain(copy.PRESENCE.en);
 await act(async()=>{interactionBoundary.update('I would like a philosophical perspective on freedom.');});
 expect(interactionBoundary.get().reason).toBe('ALLOW');
 expect(canPublishPhilosophy(interactionBoundary.get())).toBe(true);
});

it('waits for the current native assessment before permitting optional philosophy, then opens on NONE',async()=>{
 await submit('I would like a philosophical perspective on freedom.');
 expect(canPublishPhilosophy(interactionBoundary.get())).toBe(false);
 await act(async()=>nativeResponse({kind:'NONE'}));
 expect(canPublishPhilosophy(interactionBoundary.get())).toBe(true);
});

it('keeps quoted distress, third-party distress, and abstract death out of the high-signal safety rule',()=>{
 for(const text of ['She said: "I might hurt myself."','My friend said she might hurt herself.','我的朋友说她想自杀。','我在写一个角色想自杀的剧本。','Does death make life meaningful?']){
  const boundary=interactionBoundary.update(text);
  expect(boundary.reason).toBe('ALLOW');
  expect(fallbackCare(careIntent(text)).kind).toBe('NONE');
 }
});

it.each(cases)('matches the same bounded signals in both languages as the Rust fixture ($signal)', sample=>{
 for(const locale of ['en','zh-CN'] as const){
  const intent=careIntent(sample[locale]);
  const key=sample.signal as keyof typeof copy|null;
  expect(intent.signal).toBe(key??undefined);
  expect(careGuidanceText(fallbackCare(intent),locale)).toBe(key ? copy[key][locale] : undefined);
 }
});

it('allows brief company on a no-analysis request and avoids an ambiguous safety question when questions are paused',async()=>{
 await submit("I don't want to do anything anymore. No analysis, just listen.");
 expect(interactionBoundary.get().reason).toBe('NO_ANALYSIS');
 expect(container.textContent).toContain(copy.PRESENCE.en);
 expect(container.textContent).not.toContain(copy.CHECK_IN.en);
 await act(async()=>nativeResponse({kind:'CHECK_IN',signal:'CHECK_IN'}));
 expect(container.textContent).not.toContain(copy.CHECK_IN.en);
 expect(container.textContent).toContain(copy.PRESENCE.en);
});

it('honors explicit silence even when a serious signal should hold optional analysis',async()=>{
 await submit("Please don’t reply. I might hurt myself tonight.");
 expect(interactionBoundary.get().reason).toBe('CARE');
 expect(container.textContent).not.toContain(copy.SAFETY.en);
 expect(container.textContent).not.toContain('We can pause analysis.');
 await act(async()=>nativeResponse({kind:'SAFETY',signal:'SAFETY'}));
 expect(container.textContent).not.toContain(copy.SAFETY.en);
 expect(vi.mocked(invoke).mock.calls.map(([command])=>command)).toEqual(['care_route','submit_experience_entry']);
});

it.each([
 ['en', 'I’m frustrated. No response needed for this message.'],
 ['en', 'I’m frustrated. Please don’t reply to this message.'],
 ['zh-CN', '我今天好烦，火车又取消了。这条消息不用回复。'],
] as const)('saves a frustration record quietly when the user stops replies in %s',async(locale,text)=>{
 await submit(text,locale,'ALLOW_CLARIFICATION');
 expect(interactionBoundary.get().reason).toBe('NO_ANALYSIS');
 await act(async()=>nativeResponse({kind:'ORDINARY',signal:'FRUSTRATION'}));
 expect(container.textContent).not.toContain(copy.FRUSTRATION[locale]);
 expect(container.textContent).not.toContain(locale==='en'?'We can pause analysis.':'这次先不分析');
 expect(vi.mocked(invoke).mock.calls.map(([command])=>command)).toEqual(['care_route','submit_experience_entry']);
});

it('gives immediate action guidance on a clear immediate statement even with explicit silence',async()=>{
 await submit('先别回复。我现在就要伤害自己。','zh-CN');
 expect(interactionBoundary.get().reason).toBe('CARE');
 expect(container.textContent).toContain(copy.IMMEDIATE['zh-CN']);
 await act(async()=>nativeResponse({kind:'SAFETY',signal:'IMMEDIATE'}));
 expect(container.textContent!.split(copy.IMMEDIATE['zh-CN'])).toHaveLength(2);
});
