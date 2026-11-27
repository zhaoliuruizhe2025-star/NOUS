import type { RefObject } from 'react';
import { getMessages, type Locale } from '../i18n';
import { LanguageSelector } from './LanguageSelector';
import './living_entrance.css';

const copy = {
  en: {
    enter: 'Enter Living Space',
    write: 'Write something',
    welcome: 'Welcome to NOUS',
    introduction: 'NOUS keeps the thoughts and experiences you share on this device. Your Self Model evolves as you add evidence and correct how NOUS understands it. You decide which understandings to keep long term.',
    invitation: 'You can start with a few words about yourself or something that happened.',
  },
  'zh-CN': {
    enter: '进入我的空间',
    write: '写下此刻的想法',
    welcome: '欢迎来到 NOUS',
    introduction: 'NOUS 会在这台设备上保留你分享的想法和经历。随着你补充依据、纠正理解，自我模型也会逐渐变化。哪些理解可以长期保留，由你决定。',
    invitation: '可以先用自己的话说说自己，或记下一件发生过的事。',
  },
};

export function LivingEntrance({
  locale, date, dateKey, status, firstUse, enterButton, onEnter, onWrite, onLocaleChange,
}: {
  locale: Locale;
  date: Date;
  dateKey: string;
  status: 'initializing' | 'ready' | 'error';
  firstUse: boolean;
  enterButton: RefObject<HTMLButtonElement | null>;
  onEnter: () => void;
  onWrite: () => void;
  onLocaleChange: (locale: Locale) => void;
}) {
  const words = copy[locale];
  const messages = getMessages(locale);
  return (
    <section className="living-entrance" aria-labelledby="living-entrance-title">
      <div className="living-entrance__content">
        <time dateTime={dateKey}>{new Intl.DateTimeFormat(locale, {dateStyle: 'full'}).format(date)}</time>
        <h1 id="living-entrance-title">NOUS</h1>
        {status === 'ready' ? <>
          {firstUse && <div className="living-entrance__intro">
            <h2>{words.welcome}</h2>
            <p>{words.introduction}</p>
            <p>{words.invitation}</p>
          </div>}
          <button ref={enterButton} type="button" className="living-entrance__enter" onClick={onEnter}>{words.enter}</button>
          <button type="button" className="living-entrance__write" onClick={onWrite}>{words.write}</button>
        </> : <p role="status">{status === 'error' ? messages.database.error : messages.visual.entering}</p>}
        <div className="living-entrance__language">
          <LanguageSelector label={messages.languageLabel} locale={locale} languageNames={messages.languages} onChange={onLocaleChange} />
        </div>
      </div>
    </section>
  );
}
