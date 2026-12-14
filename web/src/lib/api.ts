import { t } from './i18n';

export type Mode = 'round_robin' | 'fallback';

export interface ProxyRow {
  address: string;
  raw: string;
  protocol: 'http' | 'socks5';
  username: string | null;
  alive: boolean;
  failCount: number;
}

export interface State {
  stats: { total: number; alive: number; dead: number };
  mode: Mode;
  /** Port the proxy gateway listens on. */
  port: number;
  fallbackMs: number;
  testTimeoutSecs: number;
  testLimit: number;
  healthCheckUrl: string;
  healthCheckIntervalSecs: number;
  grafanaUrl: string | null;
  authEnabled: boolean;
  proxies: ProxyRow[];
  rawText: string;
}

export interface TestResult {
  input: string;
  address: string | null;
  ok: boolean;
  latency_ms: number | null;
  ip: string | null;
  error_kind: 'invalid' | 'timeout' | 'connect' | 'http' | 'other' | null;
  error: string | null;
  fail_count: number | null;
}

async function call<T>(method: string, path: string, body?: unknown, signal?: AbortSignal): Promise<T> {
  const res = await fetch(path, {
    method,
    credentials: 'same-origin',
    headers: body === undefined ? {} : { 'Content-Type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
    signal,
  });
  if (res.status === 401) {
    location.href = '/login';
    throw new Error(t('toast.session'));
  }
  const data = await res.json().catch(() => ({}));
  if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
  return data as T;
}

export const api = {
  state: () => call<State>('GET', '/api/state'),
  add: (text: string, mode: 'append' | 'replace') =>
    call<{ added?: number; total: number }>('POST', '/api/proxies', { text, mode }),
  edit: (oldLine: string, newLine: string) => call<{ total: number }>('PUT', '/api/proxies', { old: oldLine, new: newLine }),
  remove: (lines: string[]) => call<{ removed: number; total: number }>('DELETE', '/api/proxies', { lines }),
  test: (text: string, signal?: AbortSignal) =>
    call<{ results: TestResult[]; truncated: boolean; limit: number }>('POST', '/api/test', { text }, signal),
  setMode: (mode: Mode) => call<{ mode: Mode }>('POST', '/api/settings', { mode }),
};

/** Proxy lines in a proxies.txt-style text (no blanks, no comments). */
export function proxyLines(text: string): string[] {
  return text
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter((l) => l && !l.startsWith('#'));
}

/**
 * Tests `lines` in batches of `batch`, `parallel` batches at a time, calling
 * `onBatch` as each finishes. Stops early when `signal` aborts.
 */
export async function testInBatches(
  lines: string[],
  onBatch: (results: TestResult[]) => void,
  signal?: AbortSignal,
  batch = 10,
  parallel = 5,
) {
  const chunks: string[][] = [];
  for (let i = 0; i < lines.length; i += batch) chunks.push(lines.slice(i, i + batch));
  let next = 0;
  async function worker() {
    while (next < chunks.length && !signal?.aborted) {
      const chunk = chunks[next++];
      const res = await api.test(chunk.join('\n'), signal);
      onBatch(res.results);
    }
  }
  await Promise.all(Array.from({ length: Math.min(parallel, chunks.length) }, worker));
}

export function errorLabel(r: TestResult): string {
  return r.error_kind ? t(`err.${r.error_kind}`) : t('err.other');
}
