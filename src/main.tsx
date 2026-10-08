import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./app/App";
import "./styles/global.css";
import "./styles/visual.css";
import "./styles/first_experience.css";

async function mount() {
  try { if(localStorage.getItem('nous:reduce-motion')==='1')document.documentElement.dataset.task031Motion='reduce'; } catch { /* System preference remains effective. */ }
  createRoot(document.getElementById("root")!).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
void mount();
