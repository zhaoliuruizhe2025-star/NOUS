import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { flushSync } from "react-dom";

import { LanguageSelector } from "../components/LanguageSelector";
import { StructuredCapture } from "../components/StructuredCapture";
import { StructuredHistory } from "../components/StructuredHistory";
import { RawUserTurnHistory } from "../components/RawUserTurnHistory";
import { DataPortability } from "../components/DataPortability";
import { CandidateReview } from "../components/CandidateReview";
import { DurableCandidateReview } from "../components/DurableCandidateReview";
import { SelfModelReview } from "../components/SelfModelReview";
import { LivingSelfSpace } from "../components/LivingSelfSpace";
import { PeriodSynthesis } from "../components/PeriodSynthesis";
import { durableCandidateCopy } from "../components/durable_candidate_copy";
import { SemanticComparison } from "../components/SemanticComparison";
import {
  getMessages,
  resolveInitialLocale,
  type Locale,
} from "../i18n";
import { initializeDatabase } from "./database";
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
import { beginStoryCalibration, emptyStoryPreview, loadStoryCalibration, needsStoryCalibration, type StoryWorkspace } from './story_calibration';
import { InteractionPreference } from '../components/InteractionPreference';
import { MotionPreference } from '../components/MotionPreference';
import { localModelProfile, prepareLocalModel, setModelAutomatic } from './model_profile';
import { understandStartingAnswers, resumeWaitingUnderstanding } from './story_understanding';

type DatabaseStatus = "initializing" | "ready" | "error";
type ProductArea = "home" | "today" | "self" | "settings";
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
  const [locale, setLocale] = useState<Locale>(() =>
    resolveInitialLocale(navigator.language),
  );
  const [databaseStatus, setDatabaseStatus] =
    useState<DatabaseStatus>("initializing");
  const [area, setArea] = useState<ProductArea>("home");
  const [selfPanel, setSelfPanel] = useState<SelfPanel>(null);
  const [todayRawId, setTodayRawId] = useState<string | null>(null);
  const [todayGeneration, setTodayGeneration] = useState(0);
  const [historyRefreshGeneration, setHistoryRefreshGeneration] = useState(0);
  const [semanticEnabled, setSemanticEnabled] = useState(false);
  const [candidateNotice,setCandidateNotice]=useState(false);
  const [entryCount, setEntryCount] = useState<number | null>(null);
  const [wasCompleteAtLaunch] = useState(firstEntryCompleted);
  const entryComplete = useRef(wasCompleteAtLaunch);
  const [showFirstEntry, setShowFirstEntry] = useState(() => !wasCompleteAtLaunch);
  const [onboardingWorkspace, setOnboardingWorkspace] = useState<StoryWorkspace | null>(null);
  const [legacyWorkspace,setLegacyWorkspace]=useState<OnboardingWorkspace|null>(null);
  const [onboardingUnavailable, setOnboardingUnavailable] = useState(false);
  const [calibrationVisible, setCalibrationVisible] = useState(false);
  const [entryReady, setEntryReady] = useState(false);
  const transitionSerial = useRef(0);
  const messages = useMemo(() => getMessages(locale), [locale]);
  const currentDate = new Date();
  const localDateKey = `${currentDate.getFullYear()}-${String(currentDate.getMonth() + 1).padStart(2, '0')}-${String(currentDate.getDate()).padStart(2, '0')}`;

  useEffect(() => {
    document.documentElement.lang = locale;
  }, [locale]);
  useLayoutEffect(() => {
    document.documentElement.scrollTop = 0;
    document.body.scrollTop = 0;
  }, [area, selfPanel]);
  useEffect(()=>{
    if(databaseStatus!=='ready')return;
    let active=true;
    const countEntries=async()=>{try{const turns=await loadRawUserTurns();if(active){setEntryCount(turns.length);if(turns.length>0&&!isFirstEntryPreview()){if(!entryComplete.current){completeFirstEntry();entryComplete.current=true;}setShowFirstEntry(false);}}}catch{if(active)setEntryCount(null);}};
    void countEntries();
    const notice=async()=>{try{const doc=await nativeCandidateStore.load();if(active)setCandidateNotice(latestCandidateVersions(doc).some(v=>v.lifecycle==='PENDING'&&v.validity==='CURRENT'));}catch{if(active)setCandidateNotice(false);}};
    void appCognitiveLoop.recover().then(async()=>{
      await notice();
      const profile=await localModelProfile(true).catch(()=>undefined);
      const value=await nativeBetaStore.enabled(profile?.profile?.automatic);
      if(active)setSemanticEnabled(value);
      if(value){void prepareLocalModel().then(()=>resumeWaitingUnderstanding()).catch(()=>undefined);}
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
      setCalibrationVisible(needsStoryCalibration(workspace, preview));
    }).catch(() => {
      if (!active) return;
      if (preview === "first") { setOnboardingWorkspace(emptyStoryPreview()); setCalibrationVisible(true); }
      else setOnboardingUnavailable(true);
    }).finally(() => { if (active) setEntryReady(true); });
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
  // Setup must not silently reprocess a returning user's older private answers.
  useEffect(()=>{if(!wasCompleteAtLaunch&&semanticEnabled&&onboardingWorkspace)void understandStartingAnswers(onboardingWorkspace).catch(()=>undefined);},[wasCompleteAtLaunch,semanticEnabled,onboardingWorkspace]);

  function moveScene(change: () => void) {
    const update=()=>{change();document.documentElement.scrollTop=0;document.body.scrollTop=0;};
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

  function openArea(next: ProductArea) {
    moveScene(() => { setArea(next); setSelfPanel(null); });
  }

  function openSavedFromToday() {
    moveScene(() => { setArea("today"); setSelfPanel(null); });
  }

  function handleRawDeleted(id: string) {
    appCognitiveLoop.forgetSource(id);
    window.dispatchEvent(new Event('nous-data-changed'));
    setHistoryRefreshGeneration((current) => current + 1);
    if (id === todayRawId) {
      setTodayRawId(null);
      setTodayGeneration((current) => current + 1);
    }
  }

  return (
    <main className={`app-shell app-shell--${databaseStatus}`}>
      <div className="ambient-canvas" aria-hidden="true"><div className="ambient-dust">{Array.from({ length: 12 }, (_, i) => <i key={i} style={{ left: `${(i * 37 + 9) % 100}%`, top: `${(i * 23 + 12) % 100}%`, animationDelay: `${-i * 2}s` }}/>)}</div></div>
      <header className="app-header">
        <span className="wordmark">{messages.appName}</span>
        {(databaseStatus !== "ready" || calibrationVisible) && (
          <LanguageSelector label={messages.languageLabel} locale={locale} languageNames={messages.languages} onChange={setLocale} />
        )}
      </header>

      {(window as Window & { __NOUS_PREVIEW__?: boolean }).__NOUS_PREVIEW__ && <p className="preview-indicator">{locale === 'zh-CN' ? '首次体验预览 · 独立数据 · 下次启动重新开始' : 'First Experience Preview · isolated data · starts fresh next launch'}</p>}
      {databaseStatus === "ready" && entryReady ? (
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
            onChange={setOnboardingWorkspace}
            onDone={() => moveScene(() => { completeFirstEntry(); setCalibrationVisible(false); setShowFirstEntry(false); setArea('home'); setSelfPanel(null); })}
          /> : <>
          <div className="space-scene home-scene" hidden={area !== "home"}>
            <div className="home-intro">
              <time dateTime={localDateKey}>{new Intl.DateTimeFormat(locale, { weekday: "long", month: "long", day: "numeric", year: "numeric" }).format(currentDate)}</time>
              {onboardingUnavailable && showFirstEntry && (entryCount === 0 || isFirstEntryPreview()) && <div className="first-entry"><strong>{messages.visual.firstEntryTitle}</strong><p>{messages.visual.firstEntry}</p></div>}
              {!showFirstEntry && entryCount !== null && entryCount > 0 && <p>{messages.visual.returning}</p>}
            </div>
            <StructuredCapture key={todayGeneration} messages={messages} locale={locale} semanticEnabled={semanticEnabled} onConfigure={()=>openArea("settings")} onBegin={beginFirstEntry} onOpenSaved={openSavedFromToday} onRawSaved={id => {beginFirstEntry();setTodayRawId(id);setEntryCount(current=>current === null ? 1 : current+1);}} onReset={() => setTodayRawId(null)} />
            {candidateNotice&&<p><button className="text-button" onClick={()=>{moveScene(() => {setArea('self');setSelfPanel('understandings');});setCandidateNotice(false);}}>{presentVoice({type:'CANDIDATE_AVAILABLE'},locale).text}</button></p>}
            {onboardingWorkspace && onboardingWorkspace.answers.length > 0 && <section className="home-starting-point"><div><h2>{locale === 'zh-CN' ? '关于我的起点' : 'My starting point'}</h2><p>{locale === 'zh-CN' ? '最初的回答已保留。到我的空间看看已经整理出的内容；原话也随时能找回和修改。' : 'Your first answers are saved. Visit your space to see what has taken shape so far; you can revisit and revise your words anytime.'}</p></div><button className="text-button" onClick={() => openArea('self')}>{locale === 'zh-CN' ? '看看我的空间' : 'Explore my space'}</button></section>}
          </div>
          {area === "today" && <section key={selfPanel ?? "timeline"} className="space-scene today-scene" aria-label={messages.navigation.today}>
            <div className="scene-heading"><p className="scene-kicker">{messages.visual.traces}</p><h1>{messages.navigation.today}</h1></div>
            <RawUserTurnHistory messages={messages} onDeleted={handleRawDeleted} todayOnly excludedIds={[...(onboardingWorkspace?.sourceIds??[]),...(legacyWorkspace?.sourceIds??[])]} />
            <details className="today-details"><summary>{messages.visual.reviewedDetails}</summary><StructuredHistory messages={messages} refreshGeneration={historyRefreshGeneration} /></details>
          </section>}
          {area === "self" && <section key={selfPanel ?? "overview"} className="space-scene self-scene">
            {selfPanel && <button type="button" className="text-button self-panel__back" onClick={() => moveScene(() => setSelfPanel(null))}>{messages.product.self.back}</button>}
            {selfPanel === null ? <>
              <div className="scene-heading"><p className="scene-kicker">{messages.visual.evolving}</p><h1>{messages.navigation.self}</h1></div>
              <LivingSelfSpace locale={locale} portrait={onboardingWorkspace} onOpen={panel=>moveScene(()=>{if(panel==='saved')setArea('settings');setSelfPanel(panel);})}/>
              <PeriodSynthesis locale={locale} excludedIds={[...(onboardingWorkspace?.sourceIds??[]),...(legacyWorkspace?.sourceIds??[])]}/>
              <details className="self-possibilities"><summary>{locale==='zh-CN'?'我的审核与变化':'Reviews and changes'}</summary><p>{durableCandidateCopy[locale].intro}</p><button type="button" className="text-button" onClick={() => moveScene(() => setSelfPanel("understandings"))}>{messages.visual.openPossibilities}</button><button type="button" className="text-button" onClick={()=>moveScene(()=>setSelfPanel('model'))}>{locale==='zh-CN'?'查看长期理解与修改记录':'View long-term understanding and changes'}</button></details>
            </> : selfPanel === "understandings" ? <DurableCandidateReview locale={locale} /> : selfPanel === "model" ? <SelfModelReview locale={locale} /> : selfPanel==="onboarding"&&onboardingWorkspace?<OnboardingContext initial={onboardingWorkspace} locale={locale} onChange={setOnboardingWorkspace}/> : selfPanel === "candidate" ? <CandidateReview messages={messages} onClose={() => moveScene(() => setSelfPanel(null))} /> : <SemanticComparison messages={messages} onClose={() => moveScene(() => setSelfPanel(null))} />}
          </section>}
          {area === "settings" && <section key={selfPanel ?? "settings"} className="space-scene settings-scene">
            {selfPanel === null ? <SettingsHome messages={messages} locale={locale} onLocaleChange={setLocale} onOpen={panel => moveScene(() => setSelfPanel(panel))} semanticEnabled={semanticEnabled} onSemanticEnabled={changeAutomatic} legacyWorkspace={legacyWorkspace} onLegacyChange={setLegacyWorkspace} onboardingAvailable={onboardingWorkspace !== null} legacyAvailable={!!legacyWorkspace?.answers.length} storyStatus={onboardingWorkspace?.status} onBeginStory={()=>{void beginStoryCalibration().then(value=>{setOnboardingWorkspace(value);setCalibrationVisible(true);setSelfPanel(null);setArea('home')}).catch(()=>setOnboardingUnavailable(true))}}/> : <div className="self-panel">
              <button type="button" className="text-button self-panel__back" onClick={() => moveScene(() => setSelfPanel(null))}>{messages.visual.backSettings}</button>
              {selfPanel === "beta" ? <BetaDiagnostics locale={locale}/> : selfPanel === "onboarding" && onboardingWorkspace ? <OnboardingContext initial={onboardingWorkspace} locale={locale} onChange={value => { setOnboardingWorkspace(value); window.dispatchEvent(new Event('nous-data-changed')); }}/> : selfPanel==='legacy'&&legacyWorkspace?<LegacyCalibration initial={legacyWorkspace} locale={locale} onChange={value=>{setLegacyWorkspace(value);window.dispatchEvent(new Event('nous-data-changed'))}}/> : selfPanel === "saved" ? <><RawUserTurnHistory messages={messages} onDeleted={handleRawDeleted} excludedIds={[...(onboardingWorkspace?.sourceIds??[]),...(legacyWorkspace?.sourceIds??[])]} /><StructuredHistory messages={messages} refreshGeneration={historyRefreshGeneration} /></> : selfPanel === "data" ? (
                <DataPortability messages={messages} />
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
      ) : (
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
    </main>
  );
}
