// @vitest-environment jsdom
import { invoke } from '@tauri-apps/api/core';
import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { SemanticProviderSettings } from '../src/components/SemanticProviderSettings';
import { getMessages } from '../src/i18n';
vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
let root: Root, container: HTMLDivElement;
const onEnabled = vi.fn();
const emptyView = { profile: null, candidate: null, preview: false, snapshot: { status: 'NOT_CONFIGURED', configured: false, available: true, identity: null } };
beforeEach(() => {
  vi.useFakeTimers(); onEnabled.mockReset();
  vi.mocked(invoke).mockReset().mockImplementation(async command => {
    if (command === 'local_model_profile') return emptyView;
    if (command === 'semantic_provider_status') return emptyView.snapshot;
    if (command === 'local_ai_setup_status') return { stage: 'IDLE', downloadedBytes: 0, totalBytes: 0, error: null };
    if (command === 'local_ai_setup_plan') return { supported: true, reason: null, modelBytes: 6_975_879_296, runtimeBytes: 573_294_189, requiredFreeBytes: 9_000_000_000, availableDiskBytes: 50_000_000_000, gpuName: 'NVIDIA GPU', vramMib: 16303, modelPresent: false, runtimePresent: false };
    if (command === 'start_local_ai_setup') return;
    throw new Error(`Unexpected command: ${command}`);
  });
  container = document.createElement('div'); document.body.append(container); root = createRoot(container);
});
afterEach(async () => { await act(async () => root.unmount()); container.remove(); vi.useRealTimers(); });
async function render() { await act(async () => root.render(<SemanticProviderSettings messages={getMessages('zh-CN')} enabled={false} onEnabled={onEnabled}/>)); }
async function click(text: string) { const button = [...container.querySelectorAll('button')].find(b => b.textContent === text); expect(button).toBeDefined(); await act(async () => button!.click()); }
it('shows the real download size and does not download until explicit confirmation', async () => {
  await render(); await click('设置本地理解');
  expect(container.textContent).toContain('6.98 GB');
  expect(container.textContent).toContain('0.57 GB');
  expect(vi.mocked(invoke).mock.calls.some(([cmd]) => cmd === 'start_local_ai_setup')).toBe(false);
  await click('确认下载并启用');
  expect(vi.mocked(invoke).mock.calls.filter(([cmd]) => cmd === 'start_local_ai_setup')).toHaveLength(1);
});
it('can skip setup and leave Core usable without a model', async () => {
  await render(); await click('设置本地理解'); await click('暂时跳过，先使用 NOUS');
  expect(container.textContent).toContain('自动理解已关闭；你仍可正常记录');
  expect(vi.mocked(invoke).mock.calls.some(([cmd]) => cmd === 'start_local_ai_setup')).toBe(false);
  expect(onEnabled).not.toHaveBeenCalled();
});
it('reuses an existing manual profile without offering another download', async () => {
  vi.mocked(invoke).mockImplementation(async command => {
    if (command === 'local_model_profile') return { ...emptyView, profile: { runtimePath: 'C:/runtime/llama-server.exe', modelPath: 'C:/models/gemma.gguf', automatic: true } };
    if (command === 'semantic_provider_status') return emptyView.snapshot;
    if (command === 'local_ai_setup_status') return { stage: 'IDLE', downloadedBytes: 0, totalBytes: 0, error: null };
    throw new Error(`Unexpected command: ${command}`);
  });
  await render();
  expect(container.textContent).not.toContain('设置本地理解');
  expect(container.textContent).toContain('C:/models/gemma.gguf');
  expect(vi.mocked(invoke).mock.calls.some(([cmd]) => cmd === 'local_ai_setup_plan')).toBe(false);
});
it('keeps Core available and refuses setup when storage is insufficient', async () => {
  const original = vi.mocked(invoke).getMockImplementation()!;
  vi.mocked(invoke).mockImplementation(async (command, args) => command === 'local_ai_setup_plan'
    ? { supported: false, reason: 'INSUFFICIENT_DISK_SPACE', modelBytes: 6_975_879_296, runtimeBytes: 573_294_189, requiredFreeBytes: 10_000_000_000, availableDiskBytes: 1_000_000_000, gpuName: 'NVIDIA GPU', vramMib: 16303, modelPresent: false, runtimePresent: false }
    : original(command, args));
  await render(); await click('设置本地理解');
  expect(container.textContent).toContain('存储空间不足');
  expect(container.textContent).toContain('你仍可以继续使用 NOUS');
  expect(container.textContent).not.toContain('确认下载并启用');
  expect(vi.mocked(invoke).mock.calls.some(([cmd]) => cmd === 'start_local_ai_setup')).toBe(false);
});
