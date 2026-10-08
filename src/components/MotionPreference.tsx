import { useState } from 'react';
import type { Locale } from '../i18n';

export function MotionPreference({locale}:{locale:Locale}) {
  const [reduce,setReduce]=useState(document.documentElement.dataset.task031Motion==='reduce');
  const zh=locale==='zh-CN';
  return <section className="self-home__section"><label><input type="checkbox" checked={reduce} onChange={event=>{
    const value=event.target.checked;setReduce(value);
    if(value)document.documentElement.dataset.task031Motion='reduce';else delete document.documentElement.dataset.task031Motion;
    try{localStorage.setItem('nous:reduce-motion',value?'1':'0')}catch{/* This session still respects the preference. */}
  }}/>{zh?'减少动效':'Reduce motion'}</label><p>{zh?'停止环境粒子与页面过渡；手动旋转和缩放仍可使用。系统的减少动态效果设置始终优先。':'Stops ambient particles and page transitions. Manual rotation and zoom remain available. The system reduced-motion setting always takes precedence.'}</p></section>;
}
