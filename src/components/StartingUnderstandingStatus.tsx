import { useEffect, useState } from 'react';
import { appCognitiveLoop, nativeBetaStore, terminalState, type BetaRun } from '../app/beta_loop';
import type { StoryWorkspace } from '../app/story_calibration';
import type { Locale } from '../i18n';
import { understandStartingAnswers } from '../app/story_understanding';
export function StartingUnderstandingStatus({workspace,enabled,locale,onConfigure}:{workspace:StoryWorkspace;enabled:boolean;locale:Locale;onConfigure:()=>void}){
 const [runs,setRuns]=useState<BetaRun[]>([]);const zh=locale==='zh-CN';
 useEffect(()=>{let active=true;void nativeBetaStore.load().then(v=>{if(active)setRuns(v.runs);}).catch(()=>undefined);const off=appCognitiveLoop.subscribe(run=>{if(active)setRuns(old=>[...old.filter(r=>r.id!==run.id),run]);});return()=>{active=false;off();};},[]);
 const latest=workspace.answers.map(a=>runs.filter(r=>r.sourceId===a.sourceId).sort((a,b)=>b.updatedAt-a.updatedAt)[0]);
 const pending=latest.some(r=>r&&!terminalState(r.state));const failed=latest.some(r=>r?.state==='FAILED_NON_FATAL');const processed=latest.filter(r=>r?.snapshot?.semantic?.semanticUnderstandingAvailable).length;
 const noModel=latest.some(r=>r?.diagnostic==='NOT_CONFIGURED');
 if(!workspace.answers.length)return null;
 return <div className="understanding-note" role="status"><p>{!enabled||noModel?processed?(zh?'自动理解目前未启用；已经整理出的观察仍保留在这里。':'Automatic understanding is not active; existing observations remain available.'):(zh?'回答已保存，还未进行自动理解。':'Your answers are saved; automatic understanding has not run.'):pending?(zh?'正在整理你表达的内容。你可以先进入NOUS，完成后会出现在同一个空间。':'Organizing what you expressed. You can enter NOUS now; the results will appear in this same space.'):failed?(zh?'部分回答暂时没能整理，原话已保存。已有的理解仍可查看。':'Some answers could not be organized. Your original words and available understandings remain.'):processed?(zh?'这里整理的是你亲自表达的内容。你可以查看原话，也可以纠正。':'These observations organize what you expressed. View your words or correct the reading.'): (zh?'回答已保存，正在等本地理解准备好。':'Your answers are saved, waiting for local understanding to be ready.')}</p>{(!enabled||noModel)&&<button className="text-button" onClick={onConfigure}>{zh?'配置本地理解':'Set up local understanding'}</button>}{enabled&&failed&&!pending&&!noModel&&<button className="text-button" onClick={()=>void understandStartingAnswers(workspace,true)}>{zh?'再整理尚未完成的回答':'Retry unfinished answers'}</button>}</div>;
}
