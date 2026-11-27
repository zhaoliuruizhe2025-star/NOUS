// Engineering instrumentation inside the actual disposable Tauri WebView.
// No mocked provider responses or model retries. OS file picker return is fixture-bound.
window.addEventListener('DOMContentLoaded',()=>{void (async()=>{
 const report={kind:'TASK030_DESKTOP_INTEGRATION_SMOKE_NOT_QUALIFICATION',checks:[],errors:[],modelRequests:[],limitations:['Native OS file chooser is fixture-bound, not visually verified.','Candidate UI uses a separately identified Task028 engineering fixture, not a claim that Gemma generated it.']};
 const invoke=(command,args)=>window.__TAURI_INTERNALS__.invoke(command,args);
 const wait=async(fn,timeout=180000)=>{const start=Date.now();while(Date.now()-start<timeout){const value=await fn();if(value)return value;await new Promise(r=>setTimeout(r,150));}throw Error('Wait timeout');};
 const check=(name,condition,detail)=>{report.checks.push({name,passed:!!condition,detail});if(!condition)report.errors.push(name);};
 const text=()=>document.body.innerText;
 const button=label=>[...document.querySelectorAll('button')].find(b=>b.textContent?.trim()===label);
 const click=async label=>{const b=await wait(()=>button(label),10000);b.click();await new Promise(r=>setTimeout(r,120));};
 const type=(field,value)=>{Object.getOwnPropertyDescriptor(field.tagName==='TEXTAREA'?HTMLTextAreaElement.prototype:HTMLInputElement.prototype,'value').set.call(field,value);field.dispatchEvent(new Event('input',{bubbles:true}));};
 const probe=stage=>invoke('task030_probe',{stage,ui:{text:text(),url:location.href,details:[...document.querySelectorAll('details')].map(d=>({summary:d.querySelector('summary')?.textContent,open:d.open,buttons:[...d.querySelectorAll('button')].map(b=>b.textContent)}))}});
 const settled=async(before)=>{const states=[];const run=await wait(async()=>{const d=await invoke('load_beta_workspace');const latest=d.runs.filter(r=>!before.includes(r.id)).sort((a,b)=>b.updatedAt-a.updatedAt)[0];if(latest&&!states.includes(latest.state))states.push(latest.state);return latest&&['NO_QUESTION','NO_CANDIDATE','NO_RELEVANT_HISTORY','NO_USABLE_EVIDENCE','CANDIDATE_READY','CLARIFICATION_REQUIRED','FAILED_NON_FATAL'].includes(latest.state)?latest:null;});return {run,states};};
 const enter=async(value,understand=false,goalText='我想弄清最后让我拒绝这份工作的是什么。')=>{const before=(await invoke('load_beta_workspace')).runs.map(r=>r.id);const field=await wait(()=>document.querySelector('#natural-input'),10000);type(field,value);if(understand){const c=document.querySelector('.semantic-intake-controls input[type=checkbox]');c.click();await new Promise(r=>setTimeout(r,50));const goal=document.querySelector('.semantic-intake-controls input:not([type=checkbox])');type(goal,goalText);}await click('保存在本地');await wait(()=>document.querySelector('#saved-title'),10000);return before;};
 try{
  await wait(()=>document.querySelector('#natural-input'),20000);
  await probe('app-started');check('app-started',true);
  await click(button('Self')?'Self':'我的空间');const language=document.querySelector('select');language.value='zh-CN';language.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(r=>setTimeout(r,80));
  const settings=document.querySelector('.self-home__advanced');settings.open=true;
  const configure=[...document.querySelectorAll('button')].find(b=>b.textContent.includes('选择本地'));if(!configure)throw Error('Settings configure button missing');configure.click();await wait(()=>text().includes('已启用。'),10000);
  await probe('settings-enabled');check('real-settings-enable',true);
  await click('今天');
  const ordinary='今天我把花盆移到窗边，那里上午有阳光。';const first=await enter(ordinary);
  const committed=await probe('raw-committed-before-completion');check('raw-first',committed.raw.some(r=>r.text===ordinary));
  const record=await settled(first);report.modelRequests.push({path:'ordinary-record',...record});await probe('ordinary-complete');
  check('no-question-natural-end',record.run.snapshot?.semantic?.intake.action==='NO_QUESTION'&&!document.querySelector('[aria-label="可选澄清"]'),record.run.state);
  check('quiet-no-candidate',!document.querySelector('.durable-candidate')&&!text().includes('听起来'),record.run.state);
  const status=await invoke('semantic_provider_status');check('actual-cuda-placement',status.identity?.actualCudaPlacement?.offloaded===49,status.identity);
  // Two self-authored synthetic events with an explicit understanding goal exercise real retrieval/comparison.
  await click('添加另一段');const historyBefore=await enter('上个月这学期课很多，我拒绝了一份额外兼职。我想比较自己在课程很多时的选择。',true);const history=await settled(historyBefore);report.modelRequests.push({path:'historical-source',...history});await probe('history-complete');
  if(history.run.state==='CLARIFICATION_REQUIRED'){await click('跳过');}
  await click('添加另一段');const secondBefore=await enter('这周课很多，我又拒绝了一份额外兼职。我想比较自己在课程很多时的选择。',true);const current=await settled(secondBefore);report.modelRequests.push({path:'retrieval-comparison',...current});await probe('connect-complete');
  check('retrieval-real',!!current.run.snapshot?.retrieval,current.run.state);check('comparison-real',!!current.run.snapshot?.comparison,current.run.snapshot?.reasoning);
  if(current.run.state==='CLARIFICATION_REQUIRED'){await click('跳过');}
  await click('添加另一段');const qBefore=await enter('我想弄清自己为什么拒绝这份工作。报酬不错，我也想试试，但最后没答应。',true);const clarification=await settled(qBefore);report.modelRequests.push({path:'neutral-clarification',...clarification});await probe('clarification-complete');
  const s=clarification.run.snapshot?.semantic;const question=s?.intake?.question;
  check('real-legal-clarification',clarification.run.state==='CLARIFICATION_REQUIRED'&&s.trace.validation.state==='VALID'&&s.trace.guard.reason==='ALLOWED'&&text().includes(question),question);
  if(clarification.run.state==='CLARIFICATION_REQUIRED'){await click('停止');check('stop-hides-question',!text().includes(question));}
  await click('添加另一段');const fixtureBefore=await enter('我没去参加那场活动。我想弄清这件事，但还没说是哪场活动。',true,'弄清没去的是哪场活动');const fixture=await settled(fixtureBefore);report.modelRequests.push({path:'ENGINEERING_FIXTURE_NOT_GEMMA_legal_clarify',...fixture});await probe('legal-clarification-fixture');const valid=fixture.run.snapshot?.semantic;const approvedQuestion='你说的‘那场活动’是哪一场？';check('legal-guarded-clarification-ui',fixture.run.state==='CLARIFICATION_REQUIRED'&&valid?.trace?.runtimeIdentity?.provider==='TASK030_ENGINEERING_CLARIFICATION_FIXTURE_NOT_GEMMA'&&valid?.trace?.guard?.reason==='ALLOWED'&&text().includes(approvedQuestion),fixture.run.state);if(fixture.run.state==='CLARIFICATION_REQUIRED'){await click('停止');check('fixture-stop-hides-question',!text().includes(approvedQuestion));}
  // Seed only a marked architecture fixture after the Gemma-only paths have completed.
  await invoke('task030_probe',{stage:'seed-candidate-fixture',ui:{}});window.dispatchEvent(new Event('nous-candidate-changed'));await click('我的空间');
  await click('可能的理解');await wait(()=>document.querySelector('.durable-candidate'),10000);check('candidate-self-entry',text().includes('一个可能的理解'));await probe('candidate-ui');
  const feedback=[...document.querySelectorAll('summary')].find(s=>s.textContent==='哪里不对？');feedback.click();await new Promise(r=>setTimeout(r,400));await probe('feedback-open');await wait(()=>button('保存反馈'),5000);const area=document.querySelector('.durable-candidate details[open] textarea');if(area)type(area,'Task030 合成界面测试反馈，不是用户证据。');await click('保存反馈');await wait(()=>text().includes('反馈已保存在本地。'),10000);check('feedback-real-local',true);await probe('feedback-saved');
  await click('返回我的空间');await click('你的 Self Model');await wait(()=>document.querySelector('.self-model'),10000);check('self-current-history-navigation',!!document.querySelector('#self-ACTIVE')&&!!document.querySelector('#self-past'));await probe('self-ui');
  await click('返回我的空间');document.querySelector('.self-home__advanced').open=true;[...document.querySelectorAll('button')].find(b=>b.textContent.includes('选择本地')).click();await wait(()=>text().includes('已启用。'),10000);await new Promise(r=>setTimeout(r,300));await click('今天');await click('添加另一段');
  const failBefore=await enter('Task030 临时不可用测试：我整理了书桌。');const failure=await settled(failBefore);check('unavailable-raw-saved',failure.run.state==='FAILED_NON_FATAL'&&text().includes('这段经历已经保存'),failure.run.diagnostic);const prior=await probe('fallback');
  const ids=(await invoke('load_beta_workspace')).runs.map(r=>r.id);await click('重试理解（不重复保存）');await settled(ids);const retry=await probe('retry');check('retry-no-duplicate-source',prior.raw.length===retry.raw.length);
  await invoke('task030_finish',{report});
 }catch(error){report.errors.push(String(error));try{await probe('failure');await invoke('task030_finish',{report});}catch(e){console.error('Task030 disposable smoke receipt failed',e);}}
})();});
