import { useState } from 'react';
import type { Locale } from '../i18n';
import { deleteOnboardingAnswer, onboardingQuestionKeys, saveOnboardingAnswer, type OnboardingQuestionKey, type OnboardingWorkspace } from '../app/onboarding';
const labels:Record<Locale,Record<OnboardingQuestionKey,string>>={
 en:{attention:'What had your attention',context:'Context to remember',misunderstood:'What was misunderstood',interaction:'How you wanted NOUS to respond'},
 'zh-CN':{attention:'当时占据注意力的事',context:'当时的重要背景',misunderstood:'当时被误解的事',interaction:'希望 NOUS 如何回应'}
};
export function LegacyCalibration({initial,locale,onChange}:{initial:OnboardingWorkspace;locale:Locale;onChange:(v:OnboardingWorkspace)=>void}){
 const [doc,setDoc]=useState(initial),[editing,setEditing]=useState<OnboardingQuestionKey>(),[text,setText]=useState(''),[error,setError]=useState(false);
 const apply=async(action:()=>Promise<OnboardingWorkspace>)=>{try{const next=await action();setDoc(next);onChange(next);setEditing(undefined);setError(false);}catch{setError(true)}};
 return <section className="onboarding-context"><h1>{locale==='zh-CN'?'之前提供的起点':'Earlier starting context'}</h1><p>{locale==='zh-CN'?'旧版四题和所有修订仍保留。这里可以修改或删除，删除会传播到派生记录。':'Your earlier answers and revisions remain available. You can edit or delete them here.'}</p>
 {onboardingQuestionKeys.map(key=>{const a=doc.answers.find(v=>v.questionKey===key);return <section className="onboarding-context__answer" key={key}><h2>{labels[locale][key]}</h2>{editing===key?<><textarea value={text} onChange={e=>setText(e.target.value)}/><button disabled={!text.trim()} onClick={()=>void apply(()=>saveOnboardingAnswer(key,text))}>{locale==='zh-CN'?'保存':'Save'}</button><button onClick={()=>setEditing(undefined)}>{locale==='zh-CN'?'取消':'Cancel'}</button></>:<><p>{a?.text??'—'}</p><button onClick={()=>{setEditing(key);setText(a?.text??'')}}>{locale==='zh-CN'?'修改':'Edit'}</button>{a&&<button onClick={()=>void apply(()=>deleteOnboardingAnswer(key))}>{locale==='zh-CN'?'删除这道题的所有版本':'Delete all versions of this answer'}</button>}</>}</section>})}
 {error&&<p role="alert">{locale==='zh-CN'?'更改未保存':'Change was not saved'}</p>}</section>
}
