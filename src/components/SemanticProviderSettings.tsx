import { useEffect, useRef, useState } from 'react';
import type { Messages } from '../i18n';
import { providerStatus, type ProviderSnapshot } from '../app/experimental_semantic_provider';
import { localModelProfile, pickModelFile, confirmModelProfile, type LocalModelView } from '../app/model_profile';
import { acknowledgeLocalAiSetup, cancelLocalAiSetup, localAiSetupPlan, localAiSetupStatus, startLocalAiSetup, type LocalAiSetupPlan, type LocalAiSetupStatus } from '../app/local_ai_setup';

const gb=(bytes:number)=>`${(bytes/1e9).toFixed(2)} GB`;
const messagesFor=(zh:boolean)=>({
  ready:zh?'本地理解已准备好。':'Local understanding is ready.',
  off:zh?'自动理解已关闭；你仍可正常记录。':'Automatic understanding is off; recording still works.',
  missing:zh?'尚未设置本地理解。你可以先使用 NOUS。':'Local understanding is not set up. You can use NOUS now.',
  preparing:zh?'正在后台准备，你可以继续记录。':'Preparing in the background. You can keep recording.',
  failed:zh?'本地模型暂时不可用。你的记录不受影响。':'The local model is unavailable. Your records are unaffected.',
});
function setupText(stage:LocalAiSetupStatus['stage'],zh:boolean){
  const copy={
    IDLE:['可以开始准备。','Ready to prepare.'],CHECKING:['正在检查设备…','Checking your device…'],
    DOWNLOADING_MODEL:['正在下载模型…','Downloading the model…'],DOWNLOADING_RUNTIME:['正在准备运行文件…','Preparing runtime files…'],
    VERIFYING:['正在检查文件…','Checking files…'],EXTRACTING:['正在安装运行文件…','Installing runtime files…'],
    CONFIGURING:['正在保存设置…','Saving settings…'],STARTING:['正在启动本地模型…','Starting the local model…'],
    READY:['本地理解已准备好。','Local understanding is ready.'],FAILED:['暂时无法完成设置，你仍可继续记录。','Setup could not finish. You can keep recording.'],
    CANCELLED:['已暂停。之后可以继续。','Paused. You can continue later.'],
  };
  return copy[stage][zh?0:1];
}
function setupError(code:string|undefined,zh:boolean){
  const copy:Record<string,[string,string]>={
    INSUFFICIENT_DISK_SPACE:['存储空间不足。腾出空间后可以继续。','Not enough disk space. Free some space and retry.'],
    INSUFFICIENT_GPU_MEMORY:['目前没有足够的可用显存。','Not enough GPU memory is available.'],
    NVIDIA_DRIVER_UNAVAILABLE:['没有找到可用的 NVIDIA 驱动。','A usable NVIDIA driver was not found.'],
    DOWNLOAD_INTERRUPTED:['网络中断了。重试会安全地继续下载。','The connection was interrupted. Retry to resume safely.'],
    DOWNLOAD_HASH_MISMATCH:['文件校验未通过，不会使用它。','The file did not pass verification and will not be used.'],
    MODEL_START_FAILED:['文件已准备好，但模型暂时无法启动。','Files are ready, but the model could not start.'],
    PLATFORM_RUNTIME_NOT_VALIDATED:['这台设备的运行方式尚未通过验证。',"This device's local runtime is not yet validated."],
    APPLE_SILICON_REQUIRED:['这项设置需要 Apple Silicon Mac。','This setup needs an Apple Silicon Mac.'],
  };
  return (copy[code??'']??['请检查网络和存储空间后重试。','Check the connection and free space, then retry.'])[zh?0:1];
}

export function SemanticProviderSettings({messages,enabled,onEnabled}:{messages:Messages;enabled:boolean;onEnabled:(value:boolean)=>void}){
  const zh=messages.languageLabel.includes('语言'),c=messagesFor(zh);
  const [view,setView]=useState<LocalModelView>(),[provider,setProvider]=useState<ProviderSnapshot>();
  const [runtime,setRuntime]=useState(''),[model,setModel]=useState('');
  const [plan,setPlan]=useState<LocalAiSetupPlan>(),[progress,setProgress]=useState<LocalAiSetupStatus>();
  const [showPlan,setShowPlan]=useState(false),[busy,setBusy]=useState(false),[error,setError]=useState('');
  const handledReady=useRef(false);
  useEffect(()=>{let live=true;void localModelProfile().then(v=>{if(!live)return;setView(v);setProvider(v.snapshot);setRuntime((v.profile??v.candidate)?.runtimePath??'');setModel((v.profile??v.candidate)?.modelPath??'');}).catch(()=>setError(c.failed));return()=>{live=false;};},[c.failed]);
  useEffect(()=>{let live=true;const refresh=()=>void Promise.allSettled([Promise.resolve().then(providerStatus),Promise.resolve().then(localAiSetupStatus)]).then(([p,s])=>{
    if(!live)return;
    if(p.status==='fulfilled')setProvider(p.value);
    if(s.status!=='fulfilled')return;
    setProgress(s.value);
    if(s.value.stage==='READY'&&!handledReady.current){handledReady.current=true;void localModelProfile().then(v=>{if(!live)return;setView(v);setRuntime(v.profile?.runtimePath??'');setModel(v.profile?.modelPath??'');onEnabled(true);void acknowledgeLocalAiSetup();}).catch(()=>setError(c.failed));}
  });refresh();const timer=setInterval(refresh,1600);return()=>{live=false;clearInterval(timer);};},[onEnabled,c.failed]);
  async function inspect(){setShowPlan(true);setBusy(true);setError('');try{setPlan(await localAiSetupPlan());}catch{setError(zh?'暂时无法检查这台设备。':'Could not check this device.');}finally{setBusy(false);}}
  async function start(){setBusy(true);setError('');try{await startLocalAiSetup();setProgress(await localAiSetupStatus());}catch{setError(zh?'设置尚未开始，请稍后重试。':'Setup did not start. Try again shortly.');}finally{setBusy(false);}}
  async function pick(kind:'runtime'|'model'){setBusy(true);setError('');try{const path=await pickModelFile(kind);if(path)(kind==='runtime'?setRuntime:setModel)(path);}catch{setError(/Macintosh|Mac OS X/.test(navigator.userAgent)?(zh?'请选择 llama-server 或 .gguf 文件。':'Choose llama-server or a .gguf file.'):(zh?'请选择 llama-server.exe 或 .gguf 文件。':'Choose llama-server.exe or a .gguf file.'));}finally{setBusy(false);}}
  async function confirm(){setBusy(true);setError('');try{const v=await confirmModelProfile(runtime,model);setView(v);setProvider(v.snapshot);onEnabled(true);}catch{setError(zh?'这组文件未通过检查。':'These files did not pass validation.');}finally{setBusy(false);}}
  const status=!enabled?c.off:provider?.status==='READY'?c.ready:['STARTING','BUSY'].includes(provider?.status??'')?c.preparing:provider?.configured?c.preparing:provider?.status==='NOT_CONFIGURED'?c.missing:c.failed;
  const running=progress&&['CHECKING','DOWNLOADING_MODEL','DOWNLOADING_RUNTIME','VERIFYING','EXTRACTING','CONFIGURING','STARTING'].includes(progress.stage);
  const cancellable=progress&&['CHECKING','DOWNLOADING_MODEL','DOWNLOADING_RUNTIME','VERIFYING','EXTRACTING'].includes(progress.stage);
  const percent=progress?.totalBytes?Math.min(100,Math.round(100*progress.downloadedBytes/progress.totalBytes)):0;
  const isMac=/Macintosh|Mac OS X/.test(navigator.userAgent);
  const placement=(provider?.identity?.actualPlacement??provider?.identity?.actualCudaPlacement) as {backend?:string;offloaded?:number;total?:number}|undefined;
  return <section className="model-setup" aria-labelledby="semantic-settings-title">
    <h2 id="semantic-settings-title">{zh?'本地理解':'Local understanding'}</h2>
    <p>{zh?'NOUS 可以在这台设备上整理你记录中明确表达的内容。准备模型不会上传你的经历。':'NOUS can organize what you explicitly record on this device. Setup does not upload your experiences.'}</p>
    {isMac&&<p className="privacy-note">{zh?'Apple Silicon 的 Metal 设置仍需 Mac 原生验证；若无法启动，你仍可继续记录。':'Metal setup on Apple Silicon still needs native verification. Recording remains available if it cannot start.'}</p>}
    <p role="status" className="model-status">{status}</p>
    {!view?.profile&&<div className="model-setup__invitation">{!showPlan?
      <div className="model-actions"><button className="primary-button" disabled={busy} onClick={()=>void inspect()}>{zh?'设置本地理解':'Set up local understanding'}</button><button className="text-button" onClick={()=>setShowPlan(false)}>{zh?'暂时跳过，先使用 NOUS':'Skip for now and use NOUS'}</button></div>:
      <><h3>{zh?'在你的设备上准备本地理解':'Prepare local understanding on your device'}</h3>
        {plan&&<><p>{zh?`需要下载${plan.modelPresent?'的模型已在本机':'约 '+gb(plan.modelBytes)+' 的模型'}，以及${plan.runtimePresent?'已在本机':'约 '+gb(plan.runtimeBytes)} 的运行文件。需要网络连接；模型与经历分开保存。`:`Model: ${plan.modelPresent?'already present':gb(plan.modelBytes)+' download'}. Runtime: ${plan.runtimePresent?'already present':gb(plan.runtimeBytes)+' download'}. Internet is required; model files stay separate from your records.`}</p>
          <p className="model-setup__capacity">{zh?`可用空间 ${gb(plan.availableDiskBytes)} · 至少需要 ${gb(plan.requiredFreeBytes)}`:`Available ${gb(plan.availableDiskBytes)} · at least ${gb(plan.requiredFreeBytes)} needed`}</p>
          {plan.gpuName&&<p className="model-setup__capacity">{plan.gpuName} · {plan.vramMib} MiB {isMac?(zh?'统一内存':'unified memory'):(zh?'显存':'VRAM')}</p>}
          {!plan.supported&&<p role="alert">{setupError(plan.reason,zh)} {zh?'你仍可以继续使用 NOUS。':'You can still use NOUS.'}</p>}
        </>}
        {progress&&progress.stage!=='IDLE'&&<><p role="status">{setupText(progress.stage,zh)} {running&&progress.totalBytes>0?`${percent}%`:''}</p>{running&&progress.totalBytes>0&&<progress aria-label={zh?'准备进度':'Setup progress'} value={progress.downloadedBytes} max={progress.totalBytes}/>}</>}
        {progress?.stage==='FAILED'&&<p role="alert">{setupError(progress.error,zh)}</p>}
        <div className="model-actions">{plan?.supported&&!running&&progress?.stage!=='READY'&&<button className="primary-button" disabled={busy} onClick={()=>void start()}>{progress?.stage==='FAILED'||progress?.stage==='CANCELLED'?(zh?'继续准备':'Retry setup'):(zh?'确认下载并启用':'Confirm download and enable')}</button>}
          {cancellable&&<button className="secondary-button" onClick={()=>void cancelLocalAiSetup()}>{zh?'暂停准备':'Pause setup'}</button>}
          {!running&&<button className="text-button" onClick={()=>setShowPlan(false)}>{zh?'暂时跳过，先使用 NOUS':'Skip for now and use NOUS'}</button>}</div>
      </>}</div>}
    {view?.candidate&&!view.profile&&<p>{zh?'找到了此前验证使用的本地文件，可以在下方确认并沿用。':'Previously validated local files were found. You can confirm and reuse them below.'}</p>}
    <details className="model-setup__advanced"><summary>{zh?'已有自己的模型文件？':'Already have model files?'}</summary>
      <p>{isMac?(zh?'分别选择 macOS llama-server 和 Gemma GGUF。':'Choose the macOS llama-server and Gemma GGUF separately.'):(zh?'分别选择 llama-server.exe 和 Gemma GGUF。':'Choose llama-server.exe and the Gemma GGUF separately.')}</p>
      <div className="model-file"><div><strong>{zh?'运行程序':'Runtime'}</strong><small>{isMac?'llama-server':'llama-server.exe'}</small><p>{runtime||(zh?'尚未选择':'Not selected')}</p></div><button className="secondary-button" disabled={busy||!!running} onClick={()=>void pick('runtime')}>{zh?'选择运行程序':'Choose runtime'}</button></div>
      <div className="model-file"><div><strong>{zh?'模型文件':'Model weights'}</strong><small>.gguf</small><p>{model||(zh?'尚未选择':'Not selected')}</p></div><button className="secondary-button" disabled={busy||!!running} onClick={()=>void pick('model')}>{zh?'选择模型文件':'Choose model'}</button></div>
      <div className="model-actions"><button className="primary-button" disabled={busy||!!running||!runtime||!model} onClick={()=>void confirm()}>{zh?'确认并启用':'Confirm and enable'}</button></div>
    </details>
    {view?.profile&&(enabled?<button className="text-button" onClick={()=>onEnabled(false)}>{zh?'关闭自动理解':'Turn off automatic understanding'}</button>:<button className="secondary-button" onClick={()=>onEnabled(true)}>{zh?'开启自动理解':'Turn on automatic understanding'}</button>)}
    {view?.preview&&<p className="privacy-note">{zh?'预览只复用模型文件配置，回答仍在独立预览空间。':'Preview reuses only device assets; answers stay in its isolated space.'}</p>}
    {error&&<p role="alert">{error}</p>}
    <details><summary>{zh?'本机运行情况与文件来源':'Local model details and sources'}</summary><p>{status}</p>{progress?.error&&<p>{zh?'设置诊断':'Setup diagnostic'}: {progress.error}</p>}{placement?.backend&&<p>{placement.backend} · {placement.offloaded}/{placement.total} {zh?'层':'layers'}</p>}{typeof provider?.identity?.context==='number'&&<p>{zh?`上下文 ${provider.identity.context}`:`Context ${provider.identity.context}`}</p>}
      <p>{isMac?(zh?'下载来源：Google 发布的 Gemma GGUF（Apache-2.0）与 llama.cpp 官方 macOS arm64 运行包（MIT）。':'Download sources: Google Gemma GGUF (Apache-2.0) and official llama.cpp macOS arm64 runtime (MIT).'):(zh?'下载来源：Google 发布的 Gemma GGUF（Apache-2.0）与 llama.cpp 官方 b11146 运行包（MIT）；CUDA 组件受 NVIDIA 许可约束。':'Download sources: Google Gemma GGUF (Apache-2.0) and official llama.cpp b11146 runtime (MIT); CUDA components have NVIDIA license terms.')}</p>
      <p><a href="https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf" target="_blank" rel="noreferrer">Gemma</a> · <a href="https://github.com/ggml-org/llama.cpp/releases/tag/b11146" target="_blank" rel="noreferrer">llama.cpp</a>{!isMac&&<> · <a href="https://docs.nvidia.com/cuda/pdf/EULA.pdf" target="_blank" rel="noreferrer">CUDA</a></>}</p>
    </details>
  </section>;
}
