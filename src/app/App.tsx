import { LivingEntrance } from '../components/LivingEntrance';
import { ImmersiveSpace } from '../components/ImmersiveSpace';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { flushSync } from "react-dom";

import { LanguageSelector } from "../components/LanguageSelector";
import { ClarificationInbox } from '../components/ClarificationInbox';
import { StructuredCapture } from "../components/StructuredCapture";
import { StructuredHistory } from "../components/StructuredHistory";
import { RawUserTurnHistory } from "../components/RawUserTurnHistory";
import { DataPortability } from "../components/DataPortability";
import { CandidateReview } from "../components/CandidateReview";
import { DurableCandidateReview } from "../components/DurableCandidateReview";
import { SelfModelReview } from "../components/SelfModelReview";
import { PeriodSynthesis } from "../components/PeriodSynthesis";
import { SemanticComparison } from "../components/SemanticComparison";
import {
  getMessages,
  resolveInitialLocale,
  type Locale,
} from "../i18n";
import { initializeDatabase } from "./database";
import { consumeClearReceipt, readClearReceipt } from "./model_reset_ui";
import { SemanticProviderSettings } from "../components/SemanticProviderSettings";
import { nativeHistoryStore } from './historical_retrieval';
import { appCognitiveLoop, nativeBetaStore } from './beta_loop';
import { BetaDiagnostics } from '../components/BetaDiagnostics';
import { FirstTimeCalibration } from '../components/FirstTimeCalibration';
import { OnboardingContext } from '../components/OnboardingContext';
import { LegacyCalibration } from '../components/LegacyCalibration';
import { onboardingCopy } from '../components/onboarding_copy';
import { betaCopy } from '../components/beta_copy';
import { presentVoice } from './voice_interaction';
import { latestCandidateVersions, nativeCandidateStore } from './durable_candidate';
import { loadRawUserTurns } from './raw_user_turn';
import { completeFirstEntry, firstEntryCompleted, isFirstEntryPreview } from './first_entry';
import { loadOnboardingCalibration, onboardingPreview, type OnboardingWorkspace } from './onboarding';
import { beginStoryCalibration, emptyStoryPreview, loadStoryCalibration, type StoryWorkspace } from './story_calibration';
import { InteractionPreference } from '../components/InteractionPreference';
import { MotionPreference } from '../components/MotionPreference';
import { localModelProfile, prepareLocalModel, setModelAutomatic } from './model_profile';
import { understandStartingAnswers, resumeWaitingUnderstanding } from './story_understanding';

type DatabaseStatus = "initializing" | "ready" | "error";
type ProductArea = "entrance" | "home" | "today" | "self" | "settings";
type SelfPanel = "saved" | "data" | "candidate" | "understandings" | "model" | "comparison" | "beta" | "onboarding" | "legacy" | null;

function SettingsHome({
  messages,
  locale,
  onLocaleChange,
  onOpen,
  semanticEnabled,
  onSemanticEnabled,
  onboardingAvailable,
  onBeginStory,
  legacyAvailable,
  storyStatus,
  legacyWorkspace,
  onLegacyChange,
}: {
  messages: ReturnType<typeof getMessages>;
  locale: Locale;
  onLocaleChange: (locale: Locale) => void;
  onOpen: (panel: Exclude<SelfPanel, null>) => void;
  semanticEnabled: boolean;
  onSemanticEnabled: (enabled: boolean) => void;
  onboardingAvailable: boolean;
  onBeginStory:()=>void;
  legacyAvailable:boolean;
  storyStatus?:StoryWorkspace['status'];
  legacyWorkspace: OnboardingWorkspace | null;
  onLegacyChange: (value: OnboardingWorkspace) => void;
}) {
  const copy = messages.product.self;
  return (
    <section className="self-home settings-home" aria-labelledby="settings-title">
      <h1 id="settings-title">{messages.visual.settings}</h1>
      <p>{copy.intro}</p>
      <section className="self-home__section" aria-labelledby="self-language-title">
        <h2 id="self-language-title">{copy.languageTitle}</h2>
        <LanguageSelector label={messages.languageLabel} locale={locale} languageNames={messages.languages} onChange={onLocaleChange} />
      </section>
      <SemanticProviderSettings messages={messages} enabled={semanticEnabled} onEnabled={onSemanticEnabled}/>
      {legacyWorkspace && <InteractionPreference workspace={legacyWorkspace} locale={locale} onChange={onLegacyChange}/>}
      <MotionPreference locale={locale}/>
      <section className="self-home__section" aria-labelledby="self-memory-title">
        <h2 id="self-memory-title">{copy.memoryTitle}</h2>
        <p>{copy.memoryBody}</p>
        <button type="button" className="secondary-button" onClick={() => onOpen("saved")}>{copy.openSaved}</button>
      </section>
      <section className="self-home__section" aria-labelledby="self-data-title">
        <h2 id="self-data-title">{copy.dataTitle}</h2>
        <p>{copy.dataBody}</p>
        <button type="button" className="secondary-button" onClick={() => onOpen("data")}>{copy.openData}</button>
      </section>
      {onboardingAvailable && <section className="self-home__section" aria-labelledby="onboarding-context-title">
        <h2 id="onboarding-context-title">{onboardingCopy[locale].settingsTitle}</h2>
        <p>{onboardingCopy[locale].settingsBody}</p>
        <button type="button" className="secondary-button" onClick={() => onOpen("onboarding")}>{onboardingCopy[locale].edit}</button>
        {storyStatus!=='COMPLETED'&&<button type="button" className="secondary-button" onClick={onBeginStory}>{locale==='zh-CN'?'开始新版四题':'Begin four new stories'}</button>}
      </section>}
      {legacyAvailable&&<section className="self-home__section"><h2>{locale==='zh-CN'?'之前的回答':'Earlier answers'}</h2><button type="button" className="secondary-button" onClick={()=>onOpen('legacy')}>{locale==='zh-CN'?'查看旧版校准':'Review earlier calibration'}</button></section>}
      <details className="self-home__advanced">
        <summary>{copy.advancedTitle}</summary>
        <p>{copy.advancedBody}</p>
        <div className="self-home__advanced-actions">
          <button type="button" className="secondary-button" onClick={() => onOpen("comparison")}>{copy.openComparison}</button>
          <button type="button" className="secondary-button" onClick={() => onOpen("candidate")}>{copy.openCandidate}</button>
        </div>
        <button type="button" onClick={()=>onOpen('beta')}>{betaCopy[locale].diagnostics}</button>
      </details>
    </section>
  );
}

export function App() {
  const [clearedLocale, setClearedLocale] = useState(readClearReceipt);
  const [locale, setLocale] = useState<Locale>(() =>
    clearedLocale ?? resolveInitialLocale(navigator.language),
  );
  const [databaseStatus, setDatabaseStatus] =
    useState<DatabaseStatus>("initializing");
  const [area, setArea] = useState<ProductArea>(clearedLocale ? "settings" : (window as Window & {__NOUS_TASK052_BUILD__?:string}).__NOUS_TASK052_BUILD__ ? "self" : onboardingPreview() === "first" ? "home" : "entrance");
  const [selfPanel, setSelfPanel] = useState<SelfPanel>(clearedLocale ? "data" : null);
  const [{ id: todayRawId, generation: todayGeneration }, setTodayCapture] =
    useState<{ id: string | null; generation: number }>({ id: null, generation: 0 });
  const [historyRefreshGeneration, setHistoryRefreshGeneration] = useState(0);
  const [semanticEnabled, setSemanticEnabled] = useState(false);
  const [candidateNotice,setCandidateNotice]=useState(false);
  const [entryCount, setEntryCount] = useState<number | null>(null);
  const [wasCompleteAtLaunch] = useState(firstEntryCompleted);
  const [launchHadRecords,setLaunchHadRecords] = useState<boolean|null>(null);
  const entryComplete = useRef(wasCompleteAtLaunch);
  const [showFirstEntry, setShowFirstEntry] = useState(() => !wasCompleteAtLaunch);
  const [onboardingWorkspace, setOnboardingWorkspace] = useState<StoryWorkspace | null>(null);
  const [legacyWorkspace,setLegacyWorkspace]=useState<OnboardingWorkspace|null>(null);
  const [calibrationVisible, setCalibrationVisible] = useState(false);
  const [hasEnteredSpace, setHasEnteredSpace] = useState(area === 'self');
  const [spaceOriginalId, setSpaceOriginalId] = useState<string>();
  const receiptOpener = useRef<HTMLButtonElement | null>(null);
  const entranceButton = useRef<HTMLButtonElement>(null);
  const selfButton = useRef<HTMLButtonElement>(null);
  const focusOnArrival = useRef<'entrance' | 'capture' | 'home' | null>(null);
  const spaceReturn = useRef<'entrance' | 'home'>('home');
  const showEntrance = area === 'entrance' && !calibrationVisible;
  const spaceActive = area === 'self' && !calibrationVisible && databaseStatus === 'ready';
  const transitionSerial = useRef(0);
  const messages = useMemo(() => getMessages(locale), [locale]);
  const currentDate = new Date();
  const localDateKey = `${currentDate.getFullYear()}-${String(currentDate.getMonth() + 1).padStart(2, '0')}-${String(currentDate.getDate()).padStart(2, '0')}`;

  useEffect(consumeClearReceipt, []);
  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);
  useLayoutEffect(() => {
    document.documentElement.scrollTop = 0;
    document.body.scrollTop = 0;
    if (focusOnArrival.current === 'entrance' && area === 'entrance') entranceButton.current?.focus();
    else if (focusOnArrival.current === 'capture' && area === 'home') document.getElementById('natural-input')?.focus();
    else if (focusOnArrival.current === 'home' && area === 'home') {
      const opener = receiptOpener.current;
      (opener?.isConnected ? opener : selfButton.current)?.focus();
      receiptOpener.current = null;
    }
    focusOnArrival.current = null;
  }, [area, selfPanel]);
  useEffect(()=>{
    if(databaseStatus!=='ready')return;
    let active=true;
    const countEntries=async()=>{try{const turns=await loadRawUserTurns();if(active){setLaunchHadRecords(current=>current??turns.length>0);setEntryCount(turns.length);if(turns.length>0&&!isFirstEntryPreview()){if(!entryComplete.current){completeFirstEntry();entryComplete.current=true;}setShowFirstEntry(false);}}}catch{if(active)setEntryCount(null);}};
    void countEntries();
    const notice=async()=>{try{const doc=await nativeCandidateStore.load();if(active)setCandidateNotice(latestCandidateVersions(doc).some(v=>v.lifecycle==='PENDING'&&v.validity==='CURRENT'));}catch{if(active)setCandidateNotice(false);}};
    void appCognitiveLoop.recover().then(async()=>{
      await notice();
      const profile=await localModelProfile(true).catch(()=>undefined);
      const value=await nativeBetaStore.enabled(profile?.profile?.automatic);
      if(active)setSemanticEnabled(value);
      // Startup may prepare the device model, but an upgrade must not silently
      // retry an older private expression that previously failed analysis.
      if(value){void prepareLocalModel().catch(()=>undefined);}
    }).catch(()=>undefined);
    const unsubscribe=appCognitiveLoop.subscribe(run=>{if(run.state==='CANDIDATE_READY')void notice();});
    const changed=()=>{void notice();void countEntries();};window.addEventListener('nous-candidate-changed',changed);window.addEventListener('nous-data-changed',changed);
    return()=>{active=false;unsubscribe();window.removeEventListener('nous-candidate-changed',changed);window.removeEventListener('nous-data-changed',changed);};
  },[databaseStatus]);
  useEffect(() => {
    if (databaseStatus !== "ready") return;
    let active = true;
    const preview = onboardingPreview();
    Promise.resolve().then(() => loadStoryCalibration()).then(workspace => {
      if (!active) return;
      setOnboardingWorkspace(workspace);
      if (preview === "first") setCalibrationVisible(true);
    }).catch(() => {
      if (!active) return;
      if (preview === "first") { setOnboardingWorkspace(emptyStoryPreview()); setCalibrationVisible(true); }
    });
    void Promise.resolve().then(()=>loadOnboardingCalibration()).then(workspace=>{if(active)setLegacyWorkspace(workspace)}).catch(()=>undefined);
    return () => { active = false; };
  }, [databaseStatus]);
  useEffect(() => {
    if (databaseStatus !== 'ready') return;
    let active = true, serial = 0;
    const refresh = () => {
      const request = ++serial;
      void Promise.resolve().then(loadStoryCalibration).then(value => { if (active && request === serial) setOnboardingWorkspace(value); })
        .catch(() => { if (active && request === serial) setOnboardingWorkspace(null); });
    };
    window.addEventListener('nous-data-changed', refresh);
    window.addEventListener('focus', refresh);
    return () => { active = false; window.removeEventListener('nous-data-changed', refresh); window.removeEventListener('focus', refresh); };
  }, [databaseStatus]);
  function beginFirstEntry(){
    if(entryComplete.current)return;
    completeFirstEntry();
    entryComplete.current=true;
  }
  function changeAutomatic(enabled:boolean){
    if(!enabled)appCognitiveLoop.cancel();
    void nativeBetaStore.enabled(enabled).then(async value=>{await setModelAutomatic(value);setSemanticEnabled(value);if(value)void prepareLocalModel().then(()=>resumeWaitingUnderstanding()).catch(()=>undefined);}).catch(()=>undefined);
  }

  function moveScene(change: () => void) {
    const update=()=>{setClearedLocale(null);change();document.documentElement.scrollTop=0;document.body.scrollTop=0;};
    const serial = ++transitionSerial.current;
    const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches || document.documentElement.dataset.task031Motion === 'reduce';
    if (reduced) { update(); return; }
    const region = document.querySelector<HTMLElement>('.space-region');
    if (document.startViewTransition) {
      region?.classList.add('is-transitioning');
      const transition = document.startViewTransition(() => flushSync(update));
      void transition.finished.finally(() => region?.classList.remove('is-transitioning'));
      return;
    }
    if (!region?.animate) { update(); return; }
    region.getAnimations().forEach(animation => animation.cancel());
    region.style.opacity = '';
    region.style.transform = '';
    region.classList.add('is-transitioning');
    const leaving = region.animate([{ opacity: 1, transform: 'translateY(0)' }, { opacity: .48, transform: 'translateY(-4px)' }], { duration: 95, easing: 'ease-out', fill: 'forwards' });
    void leaving.finished.then(() => {
      if (transitionSerial.current !== serial) return;
      region.style.opacity = '.48';
      region.style.transform = 'translateY(-4px)';
      leaving.cancel();
      flushSync(update);
      const entering = region.animate([{ opacity: .48, transform: 'translateY(5px)' }, { opacity: 1, transform: 'translateY(0)' }], { duration: 190, easing: 'ease-out', fill: 'forwards' });
      void entering.finished.then(() => {
        if (transitionSerial.current === serial) {
          region.style.opacity = '';
          region.style.transform = '';
          region.classList.remove('is-transitioning');
          entering.cancel();
        }
      }).catch(() => undefined);
    }).catch(() => undefined);
  }

  // Incremental, optional local indexing while this app is open; no OS service,
  // network, or raw-save dependency. Resume remaining queued work next session.
  useEffect(() => {
    if (databaseStatus !== 'ready') return;
    let active=true;
    const advance=async () => {
      try { for (let batch=0;active && batch<20;batch++) {
        if (await nativeHistoryStore.advanceIndex() === 0) break;
        await new Promise(resolve => setTimeout(resolve,0));
      } } catch { /* Optional index failure is separate from readiness/raw saving. */ }
    };
    void advance();
    return () => { active=false; };
  }, [databaseStatus]);

  useEffect(() => {
    let active = true;

    initializeDatabase()
      .then(() => {
        if (active) setDatabaseStatus("ready");
      })
      .catch(() => {
        if (active) setDatabaseStatus("error");
      });

    return () => {
      active = false;
    };
  }, []);

  function openSpace(panel: SelfPanel = null, original?: { id: string; opener: HTMLButtonElement }) {
    receiptOpener.current = original?.opener ?? null;
    setSpaceOriginalId(original?.id);
    spaceReturn.current = area === 'entrance' ? 'entrance' : 'home';
    if (area === 'entrance') {
      beginFirstEntry();
      setShowFirstEntry(false);
    }
    setHasEnteredSpace(true);
    setSelfPanel(panel);
    setArea('self');
  }

  function leaveSpace() {
    focusOnArrival.current = spaceReturn.current;
    setSpaceOriginalId(undefined);
    setSelfPanel(null);
    setArea(spaceReturn.current);
  }

  function openArea(next: ProductArea) {
    if (next === 'self') openSpace();
    else moveScene(() => { setArea(next); setSelfPanel(null); });
  }

  function openSavedFromToday() {
    moveScene(() => { setArea("today"); setSelfPanel(null); });
  }

  function refreshStructuredHistory() {
    setHistoryRefreshGeneration(current => current + 1);
  }

  function handleRawDeleted(id: string) {
    appCognitiveLoop.forgetSource(id);
    window.dispatchEvent(new CustomEvent('nous-data-changed', { detail: { deletedRawId: id } }));
    refreshStructuredHistory();
    setTodayCapture(current => current.id === id ? { id: null, generation: current.generation + 1 } : current);
  }

  return (
    <>
    <main inert={spaceActive} className={`app-shell app-shell--${databaseStatus}${spaceActive ? " app-shell--immersive" : ""}${showEntrance ? " app-shell--entrance" : ""}`}>
      {(window as Window & { __NOUS_PREVIEW__?: boolean }).__NOUS_PREVIEW__ && <p className="preview-indicator">{(window as Window & { __NOUS_ISOLATED_QA__?: boolean }).__NOUS_ISOLATED_QA__ ? (locale === 'zh-CN' ? '隔离 QA · 显式数据绑定 · 当前会话可重启' : 'Isolated QA · explicit database binding · restartable session') : (locale === 'zh-CN' ? '首次体验预览 · 独立数据 · 下次启动重新开始' : 'First Experience Preview · isolated data · starts fresh next launch')}</p>}
      {showEntrance && <LivingEntrance
        locale={locale} date={currentDate} dateKey={localDateKey}
        status={databaseStatus}
        firstUse={showFirstEntry && launchHadRecords === false}
        enterButton={entranceButton} onEnter={() => openSpace()}
        onWrite={() => { beginFirstEntry(); setShowFirstEntry(false); focusOnArrival.current = 'capture'; setArea('home'); }}
        onLocaleChange={setLocale}
      />}
      <div hidden={showEntrance}>
      <div className="ambient-canvas" aria-hidden="true"><div className="ambient-dust">{Array.from({ length: 12 }, (_, i) => <i key={i} style={{ left: `${(i * 37 + 9) % 100}%`, top: `${(i * 23 + 12) % 100}%`, animationDelay: `${-i * 2}s` }}/>)}</div></div>
      <header className="app-header">
        {databaseStatus === 'ready' && !calibrationVisible
          ? <button type="button" className="wordmark entrance-link"
              aria-label={locale === 'zh-CN' ? '返回入口' : 'Return to entrance'}
              onClick={() => { focusOnArrival.current = 'entrance'; setArea('entrance'); }}>{messages.appName}</button>
          : <span className="wordmark">{messages.appName}</span>}
        {(databaseStatus !== "ready" || calibrationVisible) && (
          <LanguageSelector label={messages.languageLabel} locale={locale} languageNames={messages.languages} onChange={setLocale} />
        )}
      </header>

      {databaseStatus === "ready" && (onboardingPreview() !== "first" || onboardingWorkspace !== null) ? (
        <>
          {!calibrationVisible && <nav className="view-switcher" aria-label={messages.navigation.label}>
            <button className={area === "home" ? "view-switcher__active" : ""} type="button" aria-current={area === "home" ? "page" : undefined} onClick={() => openArea("home")}>{messages.visual.home}</button>
            <button
              className={area === "today" ? "view-switcher__active" : ""}
              type="button"
              aria-current={area === "today" ? "page" : undefined}
              onClick={() => openArea("today")}
            >
              {messages.navigation.today}
            </button>
            <button
              ref={selfButton}
              className={area === "self" ? "view-switcher__active" : ""}
              type="button"
              aria-current={area === "self" ? "page" : undefined}
              onClick={() => openArea("self")}
            >
              {messages.navigation.self}
            </button>
            <button className={area === "settings" ? "view-switcher__active" : ""} type="button" aria-current={area === "settings" ? "page" : undefined} onClick={() => openArea("settings")}>{messages.visual.settings}</button>
          </nav>}
          <div className="space-region" aria-live="off">
          {calibrationVisible && onboardingWorkspace ? <FirstTimeCalibration
            initial={onboardingPreview() === "first" ? emptyStoryPreview() : onboardingWorkspace}
            locale={locale}
            preview={onboardingPreview() === "first"}
            semanticEnabled={semanticEnabled} onSemanticEnabled={changeAutomatic}
            onChange={(workspace, savedSourceId) => {
              setOnboardingWorkspace(workspace);
              if (semanticEnabled && savedSourceId) {
                const answers = workspace.answers.filter(answer => answer.sourceId === savedSourceId);
                void understandStartingAnswers({ ...workspace, answers }).catch(() => undefined);
              }
            }}
            onDone={() => moveScene(() => { completeFirstEntry(); setCalibrationVisible(false); setShowFirstEntry(false); setArea('home'); setSelfPanel(null); })}
          /> : <>
          <div className="space-scene home-scene" hidden={area !== "home"}>
            <div className="home-intro">
              <time dateTime={localDateKey}>{new Intl.DateTimeFormat(locale, { weekday: "long", month: "long", day: "numeric", year: "numeric" }).format(currentDate)}</time>
              {!showFirstEntry && entryCount !== null && entryCount > 0 && <p>{messages.visual.returning}</p>}
            </div>
            <StructuredCapture key={todayGeneration} messages={messages} locale={locale} semanticEnabled={semanticEnabled} onConfigure={()=>openArea("settings")} onBegin={beginFirstEntry} onOpenSaved={openSavedFromToday} onViewOriginal={(id,opener)=>openSpace('saved',{id,opener})} onRawSaved={id => {beginFirstEntry();setTodayCapture(current => ({ ...current, id }));setEntryCount(current=>current === null ? 1 : current+1);}} onReset={() => setTodayCapture(current => ({ ...current, id: null }))} />
            <ClarificationInbox locale={locale} activeSourceId={todayRawId} onReview={()=>openSpace('understandings')}/>
              {candidateNotice&&<p><button className="text-button" onClick={()=>{openSpace('understandings');setCandidateNotice(false);}}>{presentVoice({type:'CANDIDATE_AVAILABLE'},locale).text}</button></p>}
            {onboardingWorkspace && onboardingWorkspace.answers.length > 0 && <section className="home-starting-point"><div><h2>{locale === 'zh-CN' ? '关于我的起点' : 'My starting point'}</h2><p>{locale === 'zh-CN' ? '最初的回答已保留。到我的空间看看已经整理出的内容；原话也随时能找回和修改。' : 'Your first answers are saved. Visit your space to see what has taken shape so far; you can revisit and revise your words anytime.'}</p></div><button className="text-button" onClick={() => openArea('self')}>{locale === 'zh-CN' ? '看看我的空间' : 'Explore my space'}</button></section>}
          </div>
          {area === "today" && <section key={selfPanel ?? "timeline"} className="space-scene today-scene" aria-label={messages.navigation.today}>
            <div className="scene-heading"><p className="scene-kicker">{messages.visual.traces}</p><h1>{messages.navigation.today}</h1></div>
            <RawUserTurnHistory messages={messages} onDeleted={handleRawDeleted} todayOnly excludedIds={[...(onboardingWorkspace?.sourceIds??[]),...(legacyWorkspace?.sourceIds??[])]} />
            <details className="today-details"><summary>{messages.visual.reviewedDetails}</summary><StructuredHistory messages={messages} refreshGeneration={historyRefreshGeneration} onDeleted={refreshStructuredHistory} /></details>
          </section>}
          {area === "settings" && <section key={selfPanel ?? "settings"} className="space-scene settings-scene">
            {selfPanel === null ? <SettingsHome messages={messages} locale={locale} onLocaleChange={setLocale} onOpen={panel => moveScene(() => setSelfPanel(panel))} semanticEnabled={semanticEnabled} onSemanticEnabled={changeAutomatic} legacyWorkspace={legacyWorkspace} onLegacyChange={setLegacyWorkspace} onboardingAvailable={onboardingWorkspace !== null} legacyAvailable={!!legacyWorkspace?.answers.length} storyStatus={onboardingWorkspace?.status} onBeginStory={()=>{void beginStoryCalibration().then(value=>{setOnboardingWorkspace(value);setCalibrationVisible(true);setSelfPanel(null);setArea('home')}).catch(()=>undefined)}}/> : <div className="self-panel">
              <button type="button" className="text-button self-panel__back" onClick={() => moveScene(() => setSelfPanel(null))}>{messages.visual.backSettings}</button>
              {selfPanel === "beta" ? <BetaDiagnostics locale={locale}/> : selfPanel === "onboarding" && onboardingWorkspace ? <OnboardingContext initial={onboardingWorkspace} locale={locale} onChange={value => { setOnboardingWorkspace(value); window.dispatchEvent(new Event('nous-data-changed')); }}/> : selfPanel==='legacy'&&legacyWorkspace?<LegacyCalibration initial={legacyWorkspace} locale={locale} onChange={value=>{setLegacyWorkspace(value);window.dispatchEvent(new Event('nous-data-changed'))}}/> : selfPanel === "saved" ? <><RawUserTurnHistory messages={messages} onDeleted={handleRawDeleted} excludedIds={[...(onboardingWorkspace?.sourceIds??[]),...(legacyWorkspace?.sourceIds??[])]} /><StructuredHistory messages={messages} refreshGeneration={historyRefreshGeneration} onDeleted={refreshStructuredHistory} /></> : selfPanel === "data" ? (
                <DataPortability messages={messages} locale={locale} cleared={clearedLocale !== null} />
              ) : selfPanel === "model" ? (
                <SelfModelReview locale={locale} />
              ) : selfPanel === "understandings" ? (
                <DurableCandidateReview locale={locale} />
              ) : selfPanel === "candidate" ? (
                <CandidateReview messages={messages} onClose={() => moveScene(() => setSelfPanel(null))} />
              ) : (
                <SemanticComparison messages={messages} onClose={() => moveScene(() => setSelfPanel(null))} />
              )}
            </div>}
          </section>}
          </>}
          </div>
        </>
      ) : !showEntrance && (
        <section className="landing" aria-labelledby="landing-title">
          <h1 id="landing-title">NOUS</h1>
          <p
            className={`database-status database-status--${databaseStatus}`}
            role="status"
          >
            <span aria-hidden="true" />
            {databaseStatus === 'error' ? messages.database[databaseStatus] : messages.visual.entering}
          </p>
        </section>
      )}
      </div>
    </main>
    {hasEnteredSpace && <ImmersiveSpace
      active={spaceActive} initialView={spaceOriginalId ? 'saved' : selfPanel === 'understandings' ? 'understandings' : undefined}
      initialSourceId={spaceOriginalId}
      locale={locale} portrait={onboardingWorkspace} onExit={leaveSpace}
      renderPanel={(panel,sourceId,recall)=>recall?.kind==='raw'?
        <RawUserTurnHistory messages={messages} onDeleted={handleRawDeleted} focusId={recall.id} recallOnly />:
        recall?<StructuredHistory messages={messages} refreshGeneration={historyRefreshGeneration}
          onDeleted={refreshStructuredHistory} focus={recall} />:panel==='time'?<PeriodSynthesis locale={locale} excludedIds={[...(onboardingWorkspace?.sourceIds??[]),...(legacyWorkspace?.sourceIds??[])]}/>:panel==='saved'?<><RawUserTurnHistory messages={messages} onDeleted={handleRawDeleted} focusId={sourceId} excludedIds={[...(onboardingWorkspace?.sourceIds??[]),...(legacyWorkspace?.sourceIds??[])]}/><StructuredHistory messages={messages} refreshGeneration={historyRefreshGeneration} onDeleted={refreshStructuredHistory}/></>:panel==='understandings'?<DurableCandidateReview locale={locale}/>:panel==='model'?<SelfModelReview locale={locale} focusVersionId={sourceId}/>:panel==='onboarding'&&onboardingWorkspace?<OnboardingContext initial={onboardingWorkspace} locale={locale} onChange={setOnboardingWorkspace}/>:<p>{locale==='zh-CN'?'这项内容当前不可用；可以返回空间继续探索。':'This content is currently unavailable. Return to space to continue.'}</p>}/>}
    </>
  );
}
