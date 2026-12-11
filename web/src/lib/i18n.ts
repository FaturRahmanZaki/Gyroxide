// Two-language UI (Indonesian default, English). Markup carries
// `data-i18n="key"` (text), `data-i18n-ph` (placeholder), `data-i18n-title`
// (title + aria-label); scripts call t() for strings they build.

export type Lang = 'id' | 'en';

const dict: Record<Lang, Record<string, string>> = {
  id: {
    'brand.subtitle': 'Proxy gateway',
    'nav.monitoring': 'Monitoring',
    'nav.proxies': 'Daftar Proxy',
    'nav.logout': 'Keluar',
    'nav.menu': 'Menu',
    'theme.toggle': 'Ganti tema',

    'login.title': 'Masuk ke Gyroxide',
    'login.subtitle': 'Gunakan AUTH_USERNAME dan AUTH_PASSWORD dari file .env.',
    'login.username': 'Username',
    'login.password': 'Password',
    'login.submit': 'Masuk',
    'login.error': 'Username atau password salah.',

    'mon.title': 'Monitoring',
    'mon.subtitle': 'Ringkasan gateway dan dashboard Grafana.',
    'mon.refresh': 'Muat ulang',
    'mon.updated': 'Diperbarui {0}',
    'mon.total': 'Total proxy',
    'mon.alive': 'Hidup',
    'mon.dead': 'Mati',
    'mon.availability': 'Ketersediaan',
    'mon.mode': 'Mode rotasi',
    'mon.health': 'Health check',
    'mon.healthEvery': 'setiap {0} dtk',
    'mon.grafana': 'Dashboard Grafana',
    'mon.openGrafana': 'Buka di Grafana',
    'mon.editUrl': 'Ubah URL',
    'mon.setUrl': 'Atur URL Grafana',
    'mon.sourceEnv': 'dari GRAFANA_URL',
    'mon.sourceLocal': 'disimpan di browser ini',
    'mon.emptyTitle': 'Grafana belum terhubung',
    'mon.emptyDesc': 'Isi GRAFANA_URL di .env, atau masukkan URL dashboard Grafana di sini. Dashboard siap-impor ada di grafana/gyroxide-dashboard.json.',
    'mon.embedHint': 'Panel kosong atau menolak tersambung? Aktifkan embedding di Grafana: GF_SECURITY_ALLOW_EMBEDDING=true (dan anonymous/login yang sesuai).',
    'mon.urlTitle': 'URL dashboard Grafana',
    'mon.urlDesc': 'Disimpan di browser ini dan menimpa GRAFANA_URL. Kosongkan untuk kembali ke nilai .env.',
    'mon.kiosk': 'Mode kiosk (sembunyikan menu Grafana)',
    'mon.urlSaved': 'URL Grafana disimpan',
    'mon.urlCleared': 'Kembali memakai GRAFANA_URL',
    'mon.deadList': 'Proxy mati',
    'mon.deadNone': 'Semua proxy hidup.',
    'mon.viewAll': 'Lihat semua',

    'px.title': 'Daftar Proxy',
    'px.subtitle': 'Tambah, ubah, hapus, dan tes proxy upstream.',
    'px.add': 'Tambah',
    'px.bulk': 'Bulk upload',
    'px.testAll': 'Tes semua',
    'px.testing': 'Mengetes {0}/{1}',
    'px.cancel': 'Batal',
    'px.search': 'Cari alamat atau user…',
    'px.allProto': 'Semua protokol',
    'px.allStatus': 'Semua status',
    'px.alive': 'Hidup',
    'px.dead': 'Mati',
    'px.colAddr': 'Alamat',
    'px.colProto': 'Protokol',
    'px.colAuth': 'Auth',
    'px.colStatus': 'Status',
    'px.colFails': 'Gagal',
    'px.colTest': 'Tes terakhir',
    'px.colAct': 'Aksi',
    'px.empty': 'Belum ada proxy. Tambahkan satu atau unggah daftar.',
    'px.noMatch': 'Tidak ada proxy yang cocok dengan filter.',
    'px.selected': '{0} dipilih',
    'px.testSel': 'Tes',
    'px.copySel': 'Salin',
    'px.exportSel': 'Ekspor .txt',
    'px.deleteSel': 'Hapus',
    'px.clearSel': 'Batal pilih',
    'px.rows': 'Baris',
    'px.range': '{0}–{1} dari {2}',
    'px.prev': 'Sebelumnya',
    'px.next': 'Berikutnya',
    'px.mode': 'Mode rotasi',
    'px.modeRR': 'Round robin',
    'px.modeFB': 'Fallback',
    'px.modeRRDesc': 'Setiap request bergiliran memakai proxy hidup berikutnya.',
    'px.modeFBDesc': 'Selalu mulai dari proxy hidup teratas; pindah ke berikutnya bila tidak merespons dalam {0} ms.',
    'px.modeSaved': 'Mode rotasi diganti ke {0}',
    'px.test': 'Tes',
    'px.edit': 'Ubah',
    'px.copy': 'Salin',
    'px.delete': 'Hapus',
    'px.pass': 'Lolos',
    'px.fail': 'Gagal',

    'form.addTitle': 'Tambah proxy',
    'form.editTitle': 'Ubah proxy',
    'form.proxy': 'Proxy',
    'form.formatHint': 'Format: ip:port, ip:port:user:pass, http://user:pass@host:port, socks5://host:port',
    'form.save': 'Simpan',
    'form.cancel': 'Batal',
    'form.testFirst': 'Tes dulu',

    'bulk.title': 'Bulk upload',
    'bulk.append': 'Tambahkan',
    'bulk.replace': 'Ganti seluruh daftar',
    'bulk.appendDesc': 'Proxy baru ditambahkan di akhir; host:port yang sudah ada dilewati.',
    'bulk.replaceDesc': 'Isi proxies.txt diganti dengan teks ini. Komentar (#) ikut tersimpan.',
    'bulk.file': 'Pilih file .txt',
    'bulk.lines': '{0} baris proxy',
    'bulk.test': 'Tes daftar ini',
    'bulk.onlyPassed': 'Ambil yang lolos saja',
    'bulk.submitAppend': 'Tambahkan',
    'bulk.submitReplace': 'Simpan daftar',
    'bulk.results': '{0} lolos, {1} gagal',

    'toast.added': '{0} proxy baru ditambahkan (total {1})',
    'toast.addedNone': 'Tidak ada proxy baru (sudah ada atau format tidak valid)',
    'toast.replaced': 'Daftar disimpan: {0} proxy',
    'toast.edited': 'Proxy diperbarui',
    'toast.deleted': '{0} proxy dihapus',
    'toast.copied': 'Disalin ke clipboard',
    'toast.testDone': 'Tes selesai: {0} lolos, {1} gagal',
    'toast.testCancelled': 'Tes dibatalkan',
    'toast.error': 'Gagal: {0}',
    'toast.session': 'Sesi habis, silakan masuk lagi',

    'confirm.title': 'Hapus proxy?',
    'confirm.deleteOne': '{0} akan dihapus dari proxies.txt.',
    'confirm.deleteMany': '{0} proxy akan dihapus dari proxies.txt.',
    'confirm.replace': 'Seluruh isi proxies.txt akan diganti. Lanjutkan?',
    'confirm.replaceTitle': 'Ganti seluruh daftar?',
    'confirm.ok': 'Ya, lanjutkan',
    'confirm.delete': 'Hapus',

    'err.timeout': 'timeout',
    'err.connect': 'gagal tersambung',
    'err.http': 'respon HTTP gagal',
    'err.invalid': 'format tidak valid',
    'err.other': 'error',
  },
  en: {
    'brand.subtitle': 'Proxy gateway',
    'nav.monitoring': 'Monitoring',
    'nav.proxies': 'Proxy list',
    'nav.logout': 'Sign out',
    'nav.menu': 'Menu',
    'theme.toggle': 'Toggle theme',

    'login.title': 'Sign in to Gyroxide',
    'login.subtitle': 'Use AUTH_USERNAME and AUTH_PASSWORD from your .env file.',
    'login.username': 'Username',
    'login.password': 'Password',
    'login.submit': 'Sign in',
    'login.error': 'Wrong username or password.',

    'mon.title': 'Monitoring',
    'mon.subtitle': 'Gateway summary and Grafana dashboard.',
    'mon.refresh': 'Refresh',
    'mon.updated': 'Updated {0}',
    'mon.total': 'Total proxies',
    'mon.alive': 'Alive',
    'mon.dead': 'Dead',
    'mon.availability': 'Availability',
    'mon.mode': 'Rotation mode',
    'mon.health': 'Health check',
    'mon.healthEvery': 'every {0}s',
    'mon.grafana': 'Grafana dashboard',
    'mon.openGrafana': 'Open in Grafana',
    'mon.editUrl': 'Change URL',
    'mon.setUrl': 'Set Grafana URL',
    'mon.sourceEnv': 'from GRAFANA_URL',
    'mon.sourceLocal': 'saved in this browser',
    'mon.emptyTitle': 'Grafana is not connected',
    'mon.emptyDesc': 'Set GRAFANA_URL in .env, or enter a Grafana dashboard URL here. A ready-to-import dashboard is in grafana/gyroxide-dashboard.json.',
    'mon.embedHint': 'Panel blank or refused to connect? Enable embedding in Grafana: GF_SECURITY_ALLOW_EMBEDDING=true (plus suitable anonymous/login settings).',
    'mon.urlTitle': 'Grafana dashboard URL',
    'mon.urlDesc': 'Saved in this browser and overrides GRAFANA_URL. Leave empty to go back to the .env value.',
    'mon.kiosk': 'Kiosk mode (hide Grafana chrome)',
    'mon.urlSaved': 'Grafana URL saved',
    'mon.urlCleared': 'Back to GRAFANA_URL',
    'mon.deadList': 'Dead proxies',
    'mon.deadNone': 'All proxies are alive.',
    'mon.viewAll': 'View all',

    'px.title': 'Proxy list',
    'px.subtitle': 'Add, edit, delete and test upstream proxies.',
    'px.add': 'Add',
    'px.bulk': 'Bulk upload',
    'px.testAll': 'Test all',
    'px.testing': 'Testing {0}/{1}',
    'px.cancel': 'Cancel',
    'px.search': 'Search address or user…',
    'px.allProto': 'All protocols',
    'px.allStatus': 'All statuses',
    'px.alive': 'Alive',
    'px.dead': 'Dead',
    'px.colAddr': 'Address',
    'px.colProto': 'Protocol',
    'px.colAuth': 'Auth',
    'px.colStatus': 'Status',
    'px.colFails': 'Fails',
    'px.colTest': 'Last test',
    'px.colAct': 'Actions',
    'px.empty': 'No proxies yet. Add one or upload a list.',
    'px.noMatch': 'No proxies match the filters.',
    'px.selected': '{0} selected',
    'px.testSel': 'Test',
    'px.copySel': 'Copy',
    'px.exportSel': 'Export .txt',
    'px.deleteSel': 'Delete',
    'px.clearSel': 'Clear',
    'px.rows': 'Rows',
    'px.range': '{0}–{1} of {2}',
    'px.prev': 'Previous',
    'px.next': 'Next',
    'px.mode': 'Rotation mode',
    'px.modeRR': 'Round robin',
    'px.modeFB': 'Fallback',
    'px.modeRRDesc': 'Each request takes the next alive proxy in turn.',
    'px.modeFBDesc': 'Always start at the first alive proxy; move on if it does not answer within {0} ms.',
    'px.modeSaved': 'Rotation mode set to {0}',
    'px.test': 'Test',
    'px.edit': 'Edit',
    'px.copy': 'Copy',
    'px.delete': 'Delete',
    'px.pass': 'Pass',
    'px.fail': 'Fail',

    'form.addTitle': 'Add proxy',
    'form.editTitle': 'Edit proxy',
    'form.proxy': 'Proxy',
    'form.formatHint': 'Format: ip:port, ip:port:user:pass, http://user:pass@host:port, socks5://host:port',
    'form.save': 'Save',
    'form.cancel': 'Cancel',
    'form.testFirst': 'Test first',

    'bulk.title': 'Bulk upload',
    'bulk.append': 'Append',
    'bulk.replace': 'Replace whole list',
    'bulk.appendDesc': 'New proxies go to the end; host:port already in the list is skipped.',
    'bulk.replaceDesc': 'proxies.txt is replaced by this text. Comments (#) are kept.',
    'bulk.file': 'Choose .txt file',
    'bulk.lines': '{0} proxy lines',
    'bulk.test': 'Test this list',
    'bulk.onlyPassed': 'Keep passed only',
    'bulk.submitAppend': 'Append',
    'bulk.submitReplace': 'Save list',
    'bulk.results': '{0} passed, {1} failed',

    'toast.added': '{0} new proxies added (total {1})',
    'toast.addedNone': 'No new proxies (already listed or invalid format)',
    'toast.replaced': 'List saved: {0} proxies',
    'toast.edited': 'Proxy updated',
    'toast.deleted': '{0} proxies deleted',
    'toast.copied': 'Copied to clipboard',
    'toast.testDone': 'Test finished: {0} passed, {1} failed',
    'toast.testCancelled': 'Test cancelled',
    'toast.error': 'Failed: {0}',
    'toast.session': 'Session expired, please sign in again',

    'confirm.title': 'Delete proxy?',
    'confirm.deleteOne': '{0} will be removed from proxies.txt.',
    'confirm.deleteMany': '{0} proxies will be removed from proxies.txt.',
    'confirm.replace': 'The whole proxies.txt will be replaced. Continue?',
    'confirm.replaceTitle': 'Replace the whole list?',
    'confirm.ok': 'Yes, continue',
    'confirm.delete': 'Delete',

    'err.timeout': 'timeout',
    'err.connect': 'connect failed',
    'err.http': 'HTTP failed',
    'err.invalid': 'invalid format',
    'err.other': 'error',
  },
};

const LANG_KEY = 'gyroxide.lang';

export function getLang(): Lang {
  try {
    const v = localStorage.getItem(LANG_KEY);
    if (v === 'id' || v === 'en') return v;
  } catch {}
  return 'id';
}

export function t(key: string, ...args: (string | number)[]): string {
  const s = dict[getLang()][key] ?? dict.id[key] ?? key;
  return s.replace(/\{(\d+)\}/g, (_, i) => String(args[Number(i)] ?? ''));
}

export function applyI18n(root: ParentNode = document) {
  document.documentElement.lang = getLang();
  root.querySelectorAll<HTMLElement>('[data-i18n]').forEach((el) => {
    el.textContent = t(el.dataset.i18n!);
  });
  root.querySelectorAll<HTMLInputElement>('[data-i18n-ph]').forEach((el) => {
    el.placeholder = t(el.dataset.i18nPh!);
  });
  root.querySelectorAll<HTMLElement>('[data-i18n-title]').forEach((el) => {
    const v = t(el.dataset.i18nTitle!);
    el.title = v;
    el.setAttribute('aria-label', v);
  });
}

export function setLang(lang: Lang) {
  try {
    localStorage.setItem(LANG_KEY, lang);
  } catch {}
  applyI18n();
  document.dispatchEvent(new CustomEvent('langchange'));
}
