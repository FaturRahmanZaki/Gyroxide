import { applyI18n, getLang, setLang, t } from './i18n';

export function $(sel: string, root: ParentNode = document) {
  return root.querySelector(sel) as HTMLElement;
}

export function esc(s: string): string {
  return s.replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c]!);
}

let toastTimer: number | undefined;
export function toast(message: string, kind: 'ok' | 'err' | 'info' = 'ok') {
  const el = $('#toast');
  if (!el) return;
  el.textContent = message;
  el.dataset.kind = kind;
  el.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => (el.hidden = true), 3200);
}

export async function copyText(text: string) {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    const ta = document.createElement('textarea');
    ta.value = text;
    document.body.append(ta);
    ta.select();
    document.execCommand('copy');
    ta.remove();
  }
  toast(t('toast.copied'));
}

/** Promise-based confirm built on the shared #confirmDialog. */
export function confirmDialog(title: string, message: string, okLabel: string, danger = true): Promise<boolean> {
  const dlg = $('#confirmDialog') as HTMLDialogElement;
  $('#confirmTitle', dlg).textContent = title;
  $('#confirmMsg', dlg).textContent = message;
  const ok = $('#confirmOk', dlg) as HTMLButtonElement;
  ok.textContent = okLabel;
  ok.className = danger ? 'btn btn-danger' : 'btn btn-primary';
  dlg.showModal();
  return new Promise((resolve) => {
    dlg.addEventListener('close', () => resolve(dlg.returnValue === 'ok'), { once: true });
  });
}

/** Wires the chrome shared by every page: theme, language, mobile nav. */
export function initShell() {
  applyI18n();
  const syncLang = () => {
    document.querySelectorAll<HTMLButtonElement>('[data-lang]').forEach((b) => {
      b.setAttribute('aria-pressed', String(b.dataset.lang === getLang()));
    });
  };
  syncLang();
  document.querySelectorAll<HTMLButtonElement>('[data-lang]').forEach((b) =>
    b.addEventListener('click', () => {
      setLang(b.dataset.lang as 'id' | 'en');
      syncLang();
    }),
  );

  $('#themeToggle')?.addEventListener('click', () => {
    const root = document.documentElement;
    const next = root.dataset.theme === 'dark' ? 'light' : 'dark';
    root.dataset.theme = next;
    try {
      localStorage.setItem('gyroxide.theme', next);
    } catch {}
    document.dispatchEvent(new CustomEvent('themechange'));
  });

  const shell = $('.shell');
  $('#navToggle')?.addEventListener('click', () => shell.classList.toggle('nav-open'));
  $('#navScrim')?.addEventListener('click', () => shell.classList.remove('nav-open'));

  // Close any dialog on backdrop click.
  document.querySelectorAll<HTMLDialogElement>('dialog').forEach((d) =>
    d.addEventListener('click', (e) => {
      if (e.target === d) d.close();
    }),
  );
}
