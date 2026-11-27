import { lazy, StrictMode, Suspense } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./app/App";
import "./styles/global.css";
import "./styles/visual.css";
import "./styles/first_experience.css";

// Development-only lazy boundary: fixtures and their mutation/setup must not
// enter production merely because a statically imported view is unused.
const Lab = import.meta.env.DEV ? lazy(() => import('./experiments/CandidateReasoningLab').then(module => ({ default: module.CandidateReasoningLab }))) : undefined;

async function mount() {
  try { if(localStorage.getItem('nous:reduce-motion')==='1')document.documentElement.dataset.task031Motion='reduce'; } catch { /* System preference remains effective. */ }
  const params = new URLSearchParams(window.location.search);
  if (import.meta.env.DEV && !('__TAURI_INTERNALS__' in window) && params.has('task031-visual-qa')) {
    const { installTask031VisualBridge } = await import('./experiments/task031_visual_bridge');
    installTask031VisualBridge(params.get('task031-visual-qa') ?? 'empty');
  }
  createRoot(document.getElementById("root")!).render(
    <StrictMode>
      {Lab && params.has('candidate-reasoning-lab') ? <Suspense fallback={null}><Lab /></Suspense> : <App />}
    </StrictMode>,
  );
}
void mount();

if(import.meta.env.VITE_TASK075_AUTH_QA==='1')void import('./app/task075_qa').then(m=>m.install());
