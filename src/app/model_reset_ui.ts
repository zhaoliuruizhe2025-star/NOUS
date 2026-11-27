import type { Locale } from "../i18n";
import { clearLivingSlots } from "./living_layout";

const receiptKey = "nous:self-model-cleared";

export function readClearReceipt(): Locale | null {
  try {
    const locale = sessionStorage.getItem(receiptKey);
    return locale === "en" || locale === "zh-CN" ? locale : null;
  } catch {
    return null;
  }
}

export function consumeClearReceipt(): void {
  try { sessionStorage.removeItem(receiptKey); } catch { /* Storage unavailable. */ }
}

export function reopenAfterClear(locale: Locale): void {
  clearLivingSlots();
  try { sessionStorage.setItem(receiptKey, locale); } catch { /* Reload still drops stale views. */ }
  location.reload();
}
