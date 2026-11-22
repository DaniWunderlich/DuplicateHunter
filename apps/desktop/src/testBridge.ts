import type { Bridge, Status } from './types';
export const bridge: Bridge = {
  test: true,
  async invoke<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
    const response = await fetch('/__test__/invoke', {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({command, args})});
    const result = await response.json();
    if ('error' in result) throw new Error(result.error);
    return result.value as T;
  },
  async subscribe(callback) {
    let active = true;
    let pending = false;
    const timer = window.setInterval(async () => {
      if (pending || !active) return;
      pending = true;
      try { const status = await bridge.invoke<Status>('desktop_status'); if (active) callback(status); }
      catch { /* Explicit commands surface connection errors. */ }
      finally { pending = false; }
    }, 100);
    return () => { active = false; window.clearInterval(timer); };
  },
};
