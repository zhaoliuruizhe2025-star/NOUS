import {useEffect, useState} from 'react';
import type {Locale} from '../i18n';
import quotes from '../app/ambient_quotes.json';
import {createQuoteBag} from '../app/ambient_quote_bag';
import './ambient_quote.css';

export const QUOTE_FADE_MS = 2400;
export const QUOTE_GAP_MS = 4000;
export function quoteHoldMs(text: string, locale: Locale) {
  const units = locale === 'zh-CN' ? text.length : text.split(/\s+/).length;
  return Math.max(16000, Math.min(28000, 6000 + units * (locale === 'zh-CN' ? 280 : 450)));
}

/** A decorative sibling of the scene. Only UI visibility and motion preference are observed. */
export function AmbientQuote({locale, active = true}: {locale: Locale; active?: boolean}) {
  const [session] = useState(() => {
    const bag = createQuoteBag(quotes);
    return {bag, first: bag.next()};
  });
  const [quote, setQuote] = useState(session.first);
  const [phase, setPhase] = useState<'enter' | 'hold' | 'exit' | 'gap'>('enter');
  const [environment, setEnvironment] = useState({visible: false, reduced: false});

  useEffect(() => {
    if (!active) return;
    const media = window.matchMedia?.('(prefers-reduced-motion: reduce)');
    const update = () => setEnvironment({
      visible: !document.hidden && !document.querySelector('[data-space-layer]'),
      reduced: !!media?.matches || document.documentElement.dataset.task031Motion === 'reduce',
    });
    update();
    const scene = document.querySelector('.immersive-space-session');
    const observer = new MutationObserver(update);
    if (scene) observer.observe(scene, {childList: true, subtree: true});
    observer.observe(document.documentElement, {attributes: true, attributeFilter: ['data-task031-motion']});
    document.addEventListener('visibilitychange', update);
    media?.addEventListener('change', update);
    return () => {
      observer.disconnect();
      document.removeEventListener('visibilitychange', update);
      media?.removeEventListener('change', update);
    };
  }, [active]);

  const text = locale === 'zh-CN' ? quote.zh : quote.en;
  useEffect(() => {
    if (!active || !environment.visible || environment.reduced) return;
    let timer: ReturnType<typeof setTimeout>;
    timer = setTimeout(() => {
      setPhase('enter');
      timer = setTimeout(() => {
        setPhase('hold');
        timer = setTimeout(() => {
          setPhase('exit');
          timer = setTimeout(() => {
            setPhase('gap');
            timer = setTimeout(() => setQuote(session.bag.next()), QUOTE_GAP_MS);
          }, QUOTE_FADE_MS);
        }, quoteHoldMs(text, locale));
      }, QUOTE_FADE_MS);
    }, 0);
    return () => clearTimeout(timer);
  }, [active, environment.visible, environment.reduced, session, text, locale]);

  return <div className="ambient-quote" aria-hidden="true"
    hidden={!active || !environment.visible} data-phase={phase} data-reduced={environment.reduced}
    data-quote-id={quote.id}><p lang={locale}>{text}</p></div>;
}

