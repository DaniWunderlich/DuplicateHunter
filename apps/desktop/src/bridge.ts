import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Bridge, Status } from './types';

export async function connect(): Promise<Bridge> {
  // This branch is removed by Vite from the native production bundle.
  if (import.meta.env.MODE === 'browser-test') return (await import('./testBridge')).bridge;
  return {invoke, subscribe: async callback => listen<Status>('desktop-progress', event => callback(event.payload)), test: false};
}
