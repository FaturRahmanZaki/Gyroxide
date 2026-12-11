(function () {
  'use strict';

  var PAGE_SIZES = ['10', '25', '50', 'all'];
  var STORAGE_PAGE_SIZE = 'gyroxide.pageSize';
  var STORAGE_THEME = 'gyroxide.theme';
  var STORAGE_LANG = 'gyroxide.lang';
  var STORAGE_GRAFANA_URL = 'gyroxide.grafana_url';

  var MESSAGES = {
    id: {
      'brand.subtitle': 'Proxy console',
      'nav.monitoring': 'Monitoring',
      'monitoring.dialogTitle': 'Konfigurasi Monitoring Grafana',
      'monitoring.dialogDesc': 'Masukkan tautan dashboard Grafana Anda untuk memantau metrik Gyroxide secara langsung.',
      'monitoring.inputLabel': 'URL Dashboard Grafana',
      'monitoring.inputHelp': 'Tautan disimpan di browser Anda.',
      'monitoring.saveAndOpen': 'Simpan & Buka',
      'monitoring.editTitle': 'Ubah link Grafana',
      'monitoring.clear': 'Hapus link',
      'monitoring.helpTitle': 'Panduan Setup Grafana (README.md)',
      'monitoring.step1Title': 'Endpoint Prometheus',
      'monitoring.step1Desc': 'Metrik Prometheus Gyroxide tersedia di:',
      'monitoring.step2Title': 'Konfigurasi Scrape Prometheus',
      'monitoring.step2Desc': 'Tambahkan konfigurasi berikut ke file prometheus.yml:',
      'monitoring.step3Title': 'Import Dashboard ke Grafana',
      'monitoring.step3Desc': 'Gunakan template dashboard bawaan di repositori:',
      'monitoring.step3a': 'File template dashboard: grafana/gyroxide-dashboard.json',
      'monitoring.step3b': 'Buka Grafana, masuk ke menu Dashboards > Import',
      'monitoring.step3c': 'Unggah file JSON tersebut dan pilih datasource Prometheus Anda',
      'monitoring.step3d': 'Setelah dashboard terbuka, salin URL browser Anda dan tempelkan ke kolom di atas',
      'monitoring.invalidUrl': 'Format URL tidak valid (harus diawali http:// atau https://)',
      'monitoring.urlSaved': 'Tautan Grafana berhasil disimpan',
      'monitoring.urlCleared': 'Tautan Grafana dihapus',
      'monitoring.resetDefault': 'Reset default',
      'monitoring.urlReset': 'Tautan Grafana direset ke default .env',
      'nav.logout': 'Keluar',
      'lang.label': 'Bahasa',
      'theme.toggle': 'Ganti tema',

      'stats.total': 'Total',
      'stats.totalNote': 'proxy terdaftar',
      'stats.alive': 'Alive',
      'stats.aliveNote': 'siap dipakai',
      'stats.dead': 'Dead',
      'stats.deadNote': 'perlu pemeriksaan',
      'stats.availability': 'Ketersediaan',
      'stats.availabilityNote': 'dari total proxy',

      'panel.title': 'Daftar proxy',
      'panel.desc': 'Endpoint upstream yang dipakai untuk rotasi permintaan.',
      'bulk.open': 'Unggah massal',
      'bulk.close': 'Tutup',

      'search.placeholder': 'Cari alamat, port, atau status…',
      'search.label': 'Cari proxy',
      'filter.protocol': 'Filter protokol',
      'filter.protocolAll': 'Semua protokol',
      'filter.status': 'Filter status',
      'filter.statusAll': 'Semua status',
      'filter.alive': 'Hidup',
      'filter.dead': 'Mati',
      'quick.label': 'Tambah proxy cepat',
      'quick.button': 'Tambah',

      'selection.countLabel': 'proxy dipilih',
      'selection.selectAll': 'Pilih semua hasil',
      'selection.copy': 'Salin',
      'selection.export': 'Ekspor .txt',
      'selection.delete': 'Hapus',
      'selection.clear': 'Batal',
      'selectAll.label': 'Pilih semua di halaman ini',

      'th.no': 'No.',
      'th.address': 'Alamat',
      'th.protocol': 'Protokol',
      'th.auth': 'Autentikasi',
      'th.status': 'Status',
      'th.fails': 'Gagal',
      'th.actions': 'Aksi',

      'status.alive': 'Hidup',
      'status.dead': 'Mati',

      'empty.none.title': 'Belum ada proxy',
      'empty.none.desc': 'Tambahkan proxy lewat kolom di atas atau unggah massal.',
      'empty.search.title': 'Tidak ada hasil',
      'empty.search.desc': 'Sesuaikan kata kunci pencarian atau filter yang aktif.',

      'pagination.nav': 'Navigasi halaman',
      'pagination.prev': 'Halaman sebelumnya',
      'pagination.next': 'Halaman berikutnya',
      'pagination.page': 'Halaman {0}',
      'pagination.info': 'Menampilkan {0}–{1} dari {2} proxy',
      'pagination.infoEmpty': 'Menampilkan 0 dari 0 proxy',
      'pageSize.label': 'Tampilkan',
      'pageSize.suffix': 'per halaman',
      'pageSize.all': 'Semua',

      'tabs.bulk': 'Unggah massal',
      'tabs.raw': 'Editor mentah',
      'bulk.hint': 'Satu proxy per baris. Format yang didukung: <code>ip:port</code>, <code>ip:port:user:pass</code>, <code>http://…</code>, dan <code>socks5://…</code>. Duplikat otomatis dilewati.',
      'bulk.note': 'Proxy baru ditambahkan tanpa menghapus daftar lama.',
      'bulk.submit': 'Tambahkan proxy',
      'raw.callout': 'Menyimpan dari editor ini akan menimpa seluruh isi <code>proxies.txt</code>.',
      'raw.label': 'Isi file proxies.txt',
      'raw.note': 'Gunakan hanya jika Anda perlu mengganti daftar secara keseluruhan.',
      'raw.submit': 'Simpan dan timpa',

      'tabs.test': 'Tes proxy',
      'list.testAll': 'Tes semua',
      'list.testing': 'Mengetes {0}/{1}…',
      'list.stop': 'Hentikan',
      'list.done': 'Tes selesai: {0} lolos · {1} gagal',
      'list.stopped': 'Tes dihentikan: {0} lolos · {1} gagal',
      'list.empty': 'Daftar proxy masih kosong',
      'selection.test': 'Tes',
      'test.addTitle': 'Tambahkan proxy',
      'test.addPrompt': 'Apakah Anda ingin menambahkan {0} proxy yang berhasil ke daftar proxy?',
      'test.addOk': 'Tambahkan',
      'row.test': 'Tes proxy',
      'test.hint': 'Satu proxy per baris, format sama dengan unggah massal. Proxy dites lewat server Gyroxide ke URL health check. Proxy yang sudah ada di daftar ikut diperbarui statusnya; proxy baru tidak ditambahkan otomatis.',
      'test.label': 'Proxy yang akan dites',
      'test.fill': 'Isi dari daftar',
      'test.run': 'Tes semua',
      'test.running': 'Mengetes {0} proxy…',
      'test.copyPassed': 'Salin yang lolos',
      'test.addPassed': 'Tambahkan yang lolos ke daftar',
      'test.th.proxy': 'Proxy',
      'test.th.latency': 'Latensi',
      'test.th.ip': 'IP keluar',
      'test.th.detail': 'Keterangan',
      'test.pass': 'Lolos',
      'test.fail': 'Gagal',
      'test.summary': '{0} lolos · {1} gagal · dari {2} proxy',
      'test.truncated': 'Hanya {0} baris pertama yang dites.',
      'test.err.invalid': 'Format tidak valid',
      'test.err.timeout': 'Tidak merespons dalam batas waktu tes',
      'test.err.connect': 'Tidak bisa terhubung',
      'test.err.http': 'Respons tidak sukses',
      'test.err.other': 'Gagal',
      'test.err.session': 'Sesi habis atau server menolak, muat ulang halaman',
      'test.err.network': 'Tidak bisa menghubungi server Gyroxide',
      'test.toastOk': '✓ {0} — {1} ms, IP {2}',
      'test.toastFail': '✗ {0} — {1}',
      'test.nothing': 'Belum ada proxy untuk dites',
      'test.noPassed': 'Belum ada proxy yang lolos',
      'test.copied': '{0} proxy lolos disalin',
      'test.busy': 'Tes lain masih berjalan',

      'footer.product': 'Gyroxide · Auto-rotate proxy gateway',
      'footer.metrics': 'Prometheus metrics tersedia di',

      'dialog.title': 'Konfirmasi',
      'dialog.message': 'Lanjutkan tindakan ini?',
      'dialog.cancel': 'Batal',
      'dialog.confirmDefault': 'Lanjutkan',
      'dialog.delete.title': 'Hapus proxy',
      'dialog.delete.one': 'Hapus proxy {0} dari daftar?',
      'dialog.delete.many': 'Hapus {0} proxy dari daftar?',
      'dialog.delete.note': 'Perubahan langsung disimpan ke proxies.txt.',
      'dialog.delete.ok': 'Hapus',
      'dialog.overwrite.title': 'Timpa daftar proxy',
      'dialog.overwrite.message': 'Seluruh isi proxies.txt akan diganti dengan teks pada editor. Tindakan ini tidak bisa dibatalkan.',
      'dialog.overwrite.ok': 'Simpan dan timpa',

      'toast.copied': '{0} proxy disalin',
      'toast.copyFailed': 'Gagal menyalin ke clipboard',
      'toast.proxyCopied': 'Proxy disalin',
      'toast.deleteNotFound': 'Proxy tidak ditemukan pada daftar, muat ulang halaman',
      'toast.noneSelected': 'Belum ada proxy yang dipilih',
      'toast.fillProxy': 'Isi proxy terlebih dahulu',
      'toast.nothingToAdd': 'Belum ada proxy untuk ditambahkan',

      'alert.replaceOk': 'Berhasil! {0} proxy disimpan dan di-reload.',
      'alert.replaceErr': 'Gagal memperbarui: {0}',
      'alert.appendOk': 'Berhasil menambahkan {0} proxy baru! (Total sekarang: {1} proxy)',
      'alert.appendNone': 'Tidak ada proxy baru yang ditambahkan (semua proxy sudah ada dalam daftar atau format tidak valid). Total: {0} proxy',
      'alert.appendErr': 'Gagal menambahkan: {0}',
      'alert.modeOk': 'Mode rotasi diganti ke {0}.',
      'alert.modeErr': 'Gagal menyimpan mode rotasi: {0}',
      'mode.label': 'Mode rotasi',
      'mode.desc.round_robin': 'Setiap request bergiliran memakai proxy hidup berikutnya.',
      'mode.desc.fallback': 'Selalu mulai dari proxy hidup teratas; pindah ke proxy berikutnya bila tidak merespons dalam {0} ms.'
    },

    en: {
      'brand.subtitle': 'Proxy console',
      'nav.monitoring': 'Monitoring',
      'monitoring.dialogTitle': 'Configure Grafana Monitoring',
      'monitoring.dialogDesc': 'Enter your Grafana dashboard URL to view live Gyroxide metrics.',
      'monitoring.inputLabel': 'Grafana Dashboard URL',
      'monitoring.inputHelp': 'Saved locally in your browser.',
      'monitoring.saveAndOpen': 'Save & Open',
      'monitoring.editTitle': 'Edit Grafana link',
      'monitoring.clear': 'Clear link',
      'monitoring.helpTitle': 'Grafana Setup Guide (README.md)',
      'monitoring.step1Title': 'Prometheus Endpoint',
      'monitoring.step1Desc': 'Gyroxide Prometheus metrics are available at:',
      'monitoring.step2Title': 'Prometheus Scrape Configuration',
      'monitoring.step2Desc': 'Add the following block to your prometheus.yml file:',
      'monitoring.step3Title': 'Import Dashboard into Grafana',
      'monitoring.step3Desc': 'Use the dashboard template provided in the repository:',
      'monitoring.step3a': 'Dashboard template file: grafana/gyroxide-dashboard.json',
      'monitoring.step3b': 'In Grafana, go to Dashboards > Import',
      'monitoring.step3c': 'Upload the JSON file and select your Prometheus datasource',
      'monitoring.step3d': 'Once the dashboard opens, copy the browser URL and paste it above',
      'monitoring.invalidUrl': 'Invalid URL format (must start with http:// or https://)',
      'monitoring.urlSaved': 'Grafana link saved',
      'monitoring.urlCleared': 'Grafana link cleared',
      'monitoring.resetDefault': 'Reset to default',
      'monitoring.urlReset': 'Grafana link reset to .env default',
      'nav.logout': 'Log out',
      'lang.label': 'Language',
      'theme.toggle': 'Toggle theme',

      'stats.total': 'Total',
      'stats.totalNote': 'registered proxies',
      'stats.alive': 'Alive',
      'stats.aliveNote': 'ready to use',
      'stats.dead': 'Dead',
      'stats.deadNote': 'needs attention',
      'stats.availability': 'Availability',
      'stats.availabilityNote': 'of all proxies',

      'panel.title': 'Proxy list',
      'panel.desc': 'Upstream endpoints used for request rotation.',
      'bulk.open': 'Bulk upload',
      'bulk.close': 'Close',

      'search.placeholder': 'Search address, port, or status…',
      'search.label': 'Search proxies',
      'filter.protocol': 'Protocol filter',
      'filter.protocolAll': 'All protocols',
      'filter.status': 'Status filter',
      'filter.statusAll': 'All statuses',
      'filter.alive': 'Alive',
      'filter.dead': 'Dead',
      'quick.label': 'Quick add proxy',
      'quick.button': 'Add',

      'selection.countLabel': 'proxies selected',
      'selection.selectAll': 'Select all results',
      'selection.copy': 'Copy',
      'selection.export': 'Export .txt',
      'selection.delete': 'Delete',
      'selection.clear': 'Clear',
      'selectAll.label': 'Select all on this page',

      'th.no': 'No.',
      'th.address': 'Address',
      'th.protocol': 'Protocol',
      'th.auth': 'Auth',
      'th.status': 'Status',
      'th.fails': 'Fails',
      'th.actions': 'Actions',

      'status.alive': 'Alive',
      'status.dead': 'Dead',

      'empty.none.title': 'No proxies yet',
      'empty.none.desc': 'Add proxies with the field above or use bulk upload.',
      'empty.search.title': 'No results',
      'empty.search.desc': 'Adjust the search term or the active filters.',

      'pagination.nav': 'Pagination',
      'pagination.prev': 'Previous page',
      'pagination.next': 'Next page',
      'pagination.page': 'Page {0}',
      'pagination.info': 'Showing {0}–{1} of {2} proxies',
      'pagination.infoEmpty': 'Showing 0 of 0 proxies',
      'pageSize.label': 'Show',
      'pageSize.suffix': 'per page',
      'pageSize.all': 'All',

      'tabs.bulk': 'Bulk upload',
      'tabs.raw': 'Raw editor',
      'bulk.hint': 'One proxy per line. Supported formats: <code>ip:port</code>, <code>ip:port:user:pass</code>, <code>http://…</code>, and <code>socks5://…</code>. Duplicates are skipped automatically.',
      'bulk.note': 'New proxies are added without removing the existing list.',
      'bulk.submit': 'Add proxies',
      'raw.callout': 'Saving from this editor overwrites the whole <code>proxies.txt</code>.',
      'raw.label': 'proxies.txt contents',
      'raw.note': 'Use only when you need to replace the entire list.',
      'raw.submit': 'Save and overwrite',

      'tabs.test': 'Test proxies',
      'list.testAll': 'Test all',
      'list.testing': 'Testing {0}/{1}…',
      'list.stop': 'Stop',
      'list.done': 'Test finished: {0} passed · {1} failed',
      'list.stopped': 'Test stopped: {0} passed · {1} failed',
      'list.empty': 'The proxy list is empty',
      'selection.test': 'Test',
      'test.addTitle': 'Add proxies',
      'test.addPrompt': 'Do you want to add the {0} passed proxies to the proxy list?',
      'test.addOk': 'Add',
      'row.test': 'Test proxy',
      'test.hint': 'One proxy per line, same format as bulk upload. Proxies are tested from the Gyroxide server against the health check URL. Proxies already in the list get their status updated; new ones are not added automatically.',
      'test.label': 'Proxies to test',
      'test.fill': 'Fill from list',
      'test.run': 'Test all',
      'test.running': 'Testing {0} proxies…',
      'test.copyPassed': 'Copy passed',
      'test.addPassed': 'Add passed to list',
      'test.th.proxy': 'Proxy',
      'test.th.latency': 'Latency',
      'test.th.ip': 'Exit IP',
      'test.th.detail': 'Details',
      'test.pass': 'Passed',
      'test.fail': 'Failed',
      'test.summary': '{0} passed · {1} failed · of {2} proxies',
      'test.truncated': 'Only the first {0} lines were tested.',
      'test.err.invalid': 'Invalid format',
      'test.err.timeout': 'No response within the test time limit',
      'test.err.connect': 'Could not connect',
      'test.err.http': 'Unsuccessful response',
      'test.err.other': 'Failed',
      'test.err.session': 'Session expired or the server refused, reload the page',
      'test.err.network': 'Could not reach the Gyroxide server',
      'test.toastOk': '✓ {0} — {1} ms, IP {2}',
      'test.toastFail': '✗ {0} — {1}',
      'test.nothing': 'No proxies to test',
      'test.noPassed': 'No passed proxies yet',
      'test.copied': '{0} passed proxies copied',
      'test.busy': 'Another test is still running',

      'footer.product': 'Gyroxide · Auto-rotate proxy gateway',
      'footer.metrics': 'Prometheus metrics available at',

      'dialog.title': 'Confirm',
      'dialog.message': 'Continue with this action?',
      'dialog.cancel': 'Cancel',
      'dialog.confirmDefault': 'Continue',
      'dialog.delete.title': 'Delete proxy',
      'dialog.delete.one': 'Remove proxy {0} from the list?',
      'dialog.delete.many': 'Remove {0} proxies from the list?',
      'dialog.delete.note': 'Changes are saved to proxies.txt immediately.',
      'dialog.delete.ok': 'Delete',
      'dialog.overwrite.title': 'Overwrite proxy list',
      'dialog.overwrite.message': 'The entire proxies.txt content will be replaced with the text in the editor. This cannot be undone.',
      'dialog.overwrite.ok': 'Save and overwrite',

      'toast.copied': '{0} proxies copied',
      'toast.copyFailed': 'Failed to copy to clipboard',
      'toast.proxyCopied': 'Proxy copied',
      'toast.deleteNotFound': 'Proxy not found in the list, reload the page',
      'toast.noneSelected': 'No proxies selected',
      'toast.fillProxy': 'Enter a proxy first',
      'toast.nothingToAdd': 'No proxies to add',

      'alert.replaceOk': 'Done! {0} proxies saved and reloaded.',
      'alert.replaceErr': 'Update failed: {0}',
      'alert.appendOk': 'Added {0} new proxies! (Total: {1} proxies)',
      'alert.appendNone': 'No new proxies added (all already exist or the format is invalid). Total: {0} proxies',
      'alert.appendErr': 'Add failed: {0}',
      'alert.modeOk': 'Rotation mode switched to {0}.',
      'alert.modeErr': 'Could not save the rotation mode: {0}',
      'mode.label': 'Rotation mode',
      'mode.desc.round_robin': 'Each request takes the next alive proxy in turn.',
      'mode.desc.fallback': 'Always starts at the first alive proxy; moves to the next one when a proxy does not respond within {0} ms.'
    }
  };

  var currentPage = 1;
  var allRows = [];
  var selected = new Map();
  var toastTimer = null;
  var lang = document.documentElement.lang === 'en' ? 'en' : 'id';
  /* '10' (default), '25', '50' or 'all'; remembered in the browser. */
  var pageSizeChoice = '10';
  try {
    var savedSize = localStorage.getItem(STORAGE_PAGE_SIZE);
    if (PAGE_SIZES.indexOf(savedSize) !== -1) pageSizeChoice = savedSize;
  } catch (e) {}

  function pageSize(total) {
    return pageSizeChoice === 'all' ? Math.max(total, 1) : parseInt(pageSizeChoice, 10);
  }

  function setPageSize(value) {
    if (PAGE_SIZES.indexOf(value) === -1) return;
    pageSizeChoice = value;
    try { localStorage.setItem(STORAGE_PAGE_SIZE, value); } catch (e) {}
    render(1);
  }

  function $(id) { return document.getElementById(id); }

  function t(key, args) {
    var dict = MESSAGES[lang] || MESSAGES.id;
    var str = dict[key];
    if (str === undefined) str = MESSAGES.id[key];
    if (str === undefined) return key;
    if (!args) return str;
    return str.replace(/\{(\d+)\}/g, function (match, index) {
      var value = args[Number(index)];
      return value === undefined ? match : String(value);
    });
  }

  function rowsFromDom() {
    return Array.prototype.slice.call(
      document.querySelectorAll('#proxyTableBody tr.proxy-row')
    );
  }

  function showToast(message, isError) {
    var el = $('toastNotification');
    if (!el) return;
    el.textContent = message;
    el.className = 'toast show' + (isError ? ' error' : '');
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(function () {
      el.className = 'toast' + (isError ? ' error' : '');
    }, 2600);
  }

  /* ---------------------------------------------------------------- theme */

  function currentTheme() {
    return document.documentElement.getAttribute('data-theme') === 'dark' ? 'dark' : 'light';
  }

  function applyThemeState() {
    var btn = $('themeToggle');
    if (!btn) return;
    var dark = currentTheme() === 'dark';
    btn.setAttribute('aria-pressed', dark ? 'true' : 'false');
    btn.setAttribute('aria-label', t('theme.toggle'));
    btn.setAttribute('title', t('theme.toggle'));
  }

  function toggleTheme() {
    var next = currentTheme() === 'dark' ? 'light' : 'dark';
    document.documentElement.setAttribute('data-theme', next);
    try { localStorage.setItem(STORAGE_THEME, next); } catch (e) {}
    applyThemeState();
  }

  /* ------------------------------------------------------------- language */

  function updateLangButtons() {
    var idBtn = $('langIdBtn');
    var enBtn = $('langEnBtn');
    if (idBtn) idBtn.setAttribute('aria-pressed', lang === 'id' ? 'true' : 'false');
    if (enBtn) enBtn.setAttribute('aria-pressed', lang === 'en' ? 'true' : 'false');
  }

  function updateRowStatusLabels() {
    for (var i = 0; i < allRows.length; i++) {
      var row = allRows[i];
      var text = row.querySelector('.status-text');
      if (!text) continue;
      text.textContent = row.dataset.status === 'alive' ? t('status.alive') : t('status.dead');
    }
  }

  function updateModeDesc() {
    var el = $('modeDesc');
    if (!el) return;
    el.textContent = t('mode.desc.' + el.dataset.mode, [el.dataset.fallbackMs]);
  }

  function updateBulkLabel() {
    var section = $('bulkSection');
    var label = $('toggleBulkLabel');
    if (!section || !label) return;
    label.textContent = section.hidden ? t('bulk.open') : t('bulk.close');
  }

  function translateAlert() {
    var el = document.querySelector('[data-alert-key]');
    if (!el) return;
    var span = el.querySelector('span');
    if (!span) return;
    var args = [];
    for (var i = 0; i < 4; i++) {
      var value = el.getAttribute('data-alert-arg' + i);
      if (value === null) break;
      args.push(value);
    }
    span.textContent = t(el.getAttribute('data-alert-key'), args);
  }

  function applyTranslations() {
    document.documentElement.lang = lang;

    var nodes = document.querySelectorAll('[data-i18n]');
    for (var i = 0; i < nodes.length; i++) {
      nodes[i].textContent = t(nodes[i].getAttribute('data-i18n'));
    }

    nodes = document.querySelectorAll('[data-i18n-html]');
    for (var j = 0; j < nodes.length; j++) {
      nodes[j].innerHTML = t(nodes[j].getAttribute('data-i18n-html'));
    }

    nodes = document.querySelectorAll('[data-i18n-placeholder]');
    for (var k = 0; k < nodes.length; k++) {
      nodes[k].placeholder = t(nodes[k].getAttribute('data-i18n-placeholder'));
    }

    nodes = document.querySelectorAll('[data-i18n-aria-label]');
    for (var l = 0; l < nodes.length; l++) {
      nodes[l].setAttribute('aria-label', t(nodes[l].getAttribute('data-i18n-aria-label')));
    }

    nodes = document.querySelectorAll('[data-i18n-title]');
    for (var m = 0; m < nodes.length; m++) {
      nodes[m].setAttribute('title', t(nodes[m].getAttribute('data-i18n-title')));
    }

    updateRowStatusLabels();
    updateBulkLabel();
    updateListTestButton();
    updateModeDesc();
    updateLangButtons();
    translateAlert();
  }

  function setLanguage(next) {
    if (next !== 'id' && next !== 'en') return;
    lang = next;
    try { localStorage.setItem(STORAGE_LANG, next); } catch (e) {}
    applyTranslations();
    applyThemeState();
    render(currentPage);
  }

  /* ---------------------------------------------------------------- table */

  function getFilteredRows() {
    var q = ($('searchInput').value || '').trim().toLowerCase();
    var proto = $('protoFilter').value;
    var status = $('statusFilter').value;

    return allRows.filter(function (row) {
      if (proto !== 'all' && row.dataset.proto !== proto) return false;
      if (status !== 'all' && row.dataset.status !== status) return false;
      if (!q) return true;

      var statusLabel = row.dataset.status === 'alive' ? t('status.alive') : t('status.dead');
      var haystack = [
        row.dataset.addr,
        row.dataset.proto,
        row.dataset.status,
        row.dataset.user,
        statusLabel
      ].join(' ').toLowerCase();

      return haystack.indexOf(q) !== -1;
    });
  }

  function buildPageList(page, pages) {
    var out = [];
    if (pages <= 7) {
      for (var i = 1; i <= pages; i++) out.push(i);
      return out;
    }
    out.push(1);
    if (page > 4) out.push('…');
    var from = Math.max(2, page - 1);
    var to = Math.min(pages - 1, page + 1);
    for (var p = from; p <= to; p++) out.push(p);
    if (page < pages - 3) out.push('…');
    out.push(pages);
    return out;
  }

  function renderPagination(page, pages) {
    var list = buildPageList(page, pages);
    var html = '';
    for (var i = 0; i < list.length; i++) {
      var item = list[i];
      if (item === '…') {
        html += '<span class="page-ellipsis">…</span>';
      } else {
        html += '<button type="button" class="page-btn" data-page="' + item + '"' +
          (item === page ? ' aria-current="page"' : '') +
          ' aria-label="' + t('pagination.page', [item]) + '">' + item + '</button>';
      }
    }
    $('paginationPages').innerHTML = html;
    $('prevPageBtn').disabled = page <= 1;
    $('nextPageBtn').disabled = page >= pages;
  }

  function render(page) {
    var filtered = getFilteredRows();
    var total = filtered.length;
    var size = pageSize(total);
    var pages = Math.max(1, Math.ceil(total / size));
    var target = page || 1;
    if (target > pages) target = pages;
    if (target < 1) target = 1;
    currentPage = target;

    var start = (currentPage - 1) * size;
    var end = Math.min(start + size, total);

    for (var i = 0; i < allRows.length; i++) {
      allRows[i].hidden = true;
    }

    for (var j = start; j < end; j++) {
      var row = filtered[j];
      row.hidden = false;
      row.classList.toggle('selected', selected.has(row.dataset.addr));
      var numCell = row.querySelector('.col-num');
      if (numCell) numCell.textContent = String(j + 1);
    }

    var emptyRow = $('emptyRow');
    if (emptyRow) {
      if (total === 0) {
        emptyRow.hidden = false;
        var hasAny = allRows.length > 0;
        $('emptyTitle').textContent = hasAny ? t('empty.search.title') : t('empty.none.title');
        $('emptyDesc').textContent = hasAny ? t('empty.search.desc') : t('empty.none.desc');
      } else {
        emptyRow.hidden = true;
      }
    }

    $('paginationInfo').textContent = total === 0
      ? t('pagination.infoEmpty')
      : t('pagination.info', [start + 1, end, total]);

    renderPagination(currentPage, pages);
    updateSelectAllCheckboxState();
  }

  function updateSelectAllCheckboxState() {
    var box = $('selectAllCheckbox');
    if (!box) return;
    var visible = allRows.filter(function (row) { return !row.hidden; });
    var checked = visible.filter(function (row) {
      var cb = row.querySelector('.row-checkbox');
      return cb && cb.checked;
    });
    box.checked = visible.length > 0 && checked.length === visible.length;
    box.indeterminate = checked.length > 0 && checked.length < visible.length;
  }

  function updateSelectionUI() {
    var count = selected.size;
    $('selectedCountText').textContent = String(count);
    $('selectionBar').hidden = count === 0;
    for (var i = 0; i < allRows.length; i++) {
      var row = allRows[i];
      var cb = row.querySelector('.row-checkbox');
      var isSelected = selected.has(row.dataset.addr);
      if (cb) cb.checked = isSelected;
      row.classList.toggle('selected', isSelected && !row.hidden);
    }
    updateSelectAllCheckboxState();
  }

  function handleRowCheckboxChange(cb) {
    var row = cb.closest('tr');
    if (!row) return;
    if (cb.checked) {
      selected.set(row.dataset.addr, row.dataset.raw);
    } else {
      selected.delete(row.dataset.addr);
    }
    updateSelectionUI();
  }

  function toggleSelectAll(cb) {
    var visible = allRows.filter(function (row) { return !row.hidden; });
    for (var i = 0; i < visible.length; i++) {
      var row = visible[i];
      if (cb.checked) {
        selected.set(row.dataset.addr, row.dataset.raw);
      } else {
        selected.delete(row.dataset.addr);
      }
    }
    updateSelectionUI();
  }

  function selectAllFiltered() {
    var filtered = getFilteredRows();
    for (var i = 0; i < filtered.length; i++) {
      selected.set(filtered[i].dataset.addr, filtered[i].dataset.raw);
    }
    updateSelectionUI();
  }

  function clearAllSelection() {
    selected.clear();
    updateSelectionUI();
  }

  /* ------------------------------------------------------------- actions */

  function copyText(text) {
    if (navigator.clipboard && window.isSecureContext) {
      return navigator.clipboard.writeText(text);
    }
    return new Promise(function (resolve, reject) {
      var ta = document.createElement('textarea');
      ta.value = text;
      ta.setAttribute('readonly', '');
      ta.style.position = 'fixed';
      ta.style.top = '-1000px';
      document.body.appendChild(ta);
      ta.select();
      try {
        if (document.execCommand('copy')) resolve();
        else reject(new Error('copy failed'));
      } catch (e) {
        reject(e);
      } finally {
        document.body.removeChild(ta);
      }
    });
  }

  function copySelectedProxies() {
    if (selected.size === 0) return;
    copyText(Array.from(selected.values()).join('\n'))
      .then(function () { showToast(t('toast.copied', [selected.size])); })
      .catch(function () { showToast(t('toast.copyFailed'), true); });
  }

  function exportSelectedProxies() {
    if (selected.size === 0) return;
    var blob = new Blob([Array.from(selected.values()).join('\n') + '\n'], { type: 'text/plain' });
    var url = URL.createObjectURL(blob);
    var a = document.createElement('a');
    a.href = url;
    a.download = 'proxies-selected.txt';
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    setTimeout(function () { URL.revokeObjectURL(url); }, 1000);
  }

  function copyRowProxy(btn) {
    var row = btn.closest('tr');
    if (!row) return;
    copyText(row.dataset.raw || row.dataset.addr)
      .then(function () { showToast(t('toast.proxyCopied')); })
      .catch(function () { showToast(t('toast.copyFailed'), true); });
  }

  function escapeRegExp(s) {
    return s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  }

  function textWithout(raws, addrs) {
    var lines = $('rawEditorTextarea').value.split(/\r?\n/);
    var rawSet = new Set(raws.map(function (r) { return (r || '').trim(); }));
    var patterns = addrs.map(function (a) {
      return new RegExp('(^|[^0-9.])' + escapeRegExp(a) + '(?![0-9])');
    });
    var out = [];
    for (var i = 0; i < lines.length; i++) {
      var line = lines[i];
      var trimmed = line.trim();
      if (!trimmed) { out.push(line); continue; }
      if (rawSet.has(trimmed)) continue;
      var drop = false;
      for (var p = 0; p < patterns.length; p++) {
        if (patterns[p].test(trimmed)) { drop = true; break; }
      }
      if (!drop) out.push(line);
    }
    return { text: out.join('\n'), changed: out.length !== lines.length };
  }

  function submitForm(mode, text) {
    $('formMode').value = mode;
    $('formProxies').value = text;
    $('proxyForm').submit();
  }

  function confirmAction(options) {
    var dlg = $('confirmDialog');
    if (!dlg || typeof dlg.showModal !== 'function') {
      return Promise.resolve(window.confirm(options.message));
    }
    return new Promise(function (resolve) {
      $('confirmTitle').textContent = options.title || t('dialog.title');
      $('confirmMessage').textContent = options.message;
      var okBtn = $('confirmOkBtn');
      okBtn.textContent = options.okLabel || t('dialog.confirmDefault');
      okBtn.className = 'btn ' + (options.danger === false ? 'btn-primary' : 'btn-danger');

      function onClose() {
        dlg.removeEventListener('close', onClose);
        resolve(dlg.returnValue === 'confirm');
      }
      dlg.addEventListener('close', onClose);
      dlg.returnValue = '';
      dlg.showModal();
    });
  }

  function deleteRows(rows) {
    if (!rows.length) return;
    var raws = rows.map(function (r) { return r.dataset.raw; });
    var addrs = rows.map(function (r) { return r.dataset.addr; });
    var result = textWithout(raws, addrs);
    if (!result.changed) {
      showToast(t('toast.deleteNotFound'), true);
      return;
    }
    var label = rows.length === 1
      ? t('dialog.delete.one', [addrs[0]])
      : t('dialog.delete.many', [rows.length]);
    confirmAction({
      title: t('dialog.delete.title'),
      message: label + ' ' + t('dialog.delete.note'),
      okLabel: t('dialog.delete.ok')
    }).then(function (ok) {
      if (ok) submitForm('replace', result.text);
    });
  }

  function deleteRowProxy(btn) {
    var row = btn.closest('tr');
    if (row) deleteRows([row]);
  }

  function deleteSelectedProxies() {
    var rows = allRows.filter(function (row) { return selected.has(row.dataset.addr); });
    if (!rows.length) {
      showToast(t('toast.noneSelected'), true);
      return;
    }
    deleteRows(rows);
  }

  function quickAddProxy() {
    var input = $('quickInput');
    var value = (input.value || '').trim();
    if (!value) {
      input.focus();
      showToast(t('toast.fillProxy'), true);
      return;
    }
    submitForm('append', value);
  }

  function submitBulkUpload() {
    var field = $('bulkUploadInput');
    var value = (field.value || '').trim();
    if (!value) {
      showToast(t('toast.nothingToAdd'), true);
      field.focus();
      return;
    }
    submitForm('append', value);
  }

  function submitRawEditor() {
    var value = $('rawEditorTextarea').value;
    confirmAction({
      title: t('dialog.overwrite.title'),
      message: t('dialog.overwrite.message'),
      okLabel: t('dialog.overwrite.ok')
    }).then(function (ok) {
      if (ok) submitForm('replace', value);
    });
  }

  function toggleBulkEditor() {
    var section = $('bulkSection');
    var open = section.hidden;
    section.hidden = !open;
    $('toggleBulkBtn').setAttribute('aria-expanded', open ? 'true' : 'false');
    updateBulkLabel();
    if (open) $('bulkUploadInput').focus();
  }

  function switchBulkTab(name) {
    var tabs = { upload: ['tabUploadBtn', 'bulkUploadPane'], raw: ['tabRawBtn', 'bulkRawPane'], test: ['tabTestBtn', 'bulkTestPane'] };
    Object.keys(tabs).forEach(function (key) {
      var on = key === name;
      var btn = $(tabs[key][0]);
      btn.classList.toggle('active', on);
      btn.setAttribute('aria-selected', on ? 'true' : 'false');
      $(tabs[key][1]).hidden = !on;
    });
  }

  /* ---------- Proxy test ---------- */

  var testBusy = false;
  var lastTestResults = [];

  /* The test runs on the Gyroxide server (a browser cannot route a request
     through an arbitrary proxy); this page only sends the lines and shows
     what came back. */
  function requestTest(text) {
    return fetch('/admin/test', {
      method: 'POST',
      credentials: 'same-origin',
      headers: { 'Content-Type': 'text/plain; charset=utf-8' },
      body: text
    }).then(function (res) {
      var type = res.headers.get('Content-Type') || '';
      if (!res.ok || type.indexOf('application/json') === -1) {
        throw new Error('session');
      }
      return res.json();
    }, function () {
      throw new Error('network');
    });
  }

  function testErrorText(r) {
    var label = t('test.err.' + (r.error_kind || 'other'));
    return r.error ? label + ': ' + r.error : label;
  }

  function setStat(id, value) {
    var el = $(id);
    if (el) el.textContent = value;
  }

  function refreshStats() {
    var total = allRows.length;
    var alive = allRows.filter(function (row) { return row.dataset.status === 'alive'; }).length;
    setStat('statTotal', total);
    setStat('statAlive', alive);
    setStat('statDead', total - alive);
    setStat('statAvailability', total ? (alive / total * 100).toFixed(1) + '%' : '—');
  }

  /* failCount: the server's count after the test (null when unknown). */
  function setRowStatus(row, alive, failCount) {
    row.dataset.status = alive ? 'alive' : 'dead';
    var status = row.querySelector('.status');
    if (status) status.className = 'status ' + (alive ? 'status-alive' : 'status-dead');
    var text = row.querySelector('.status-text');
    if (text) text.textContent = alive ? t('status.alive') : t('status.dead');
    var fail = row.querySelector('.fail-count');
    if (fail && failCount != null) {
      fail.textContent = String(failCount);
      fail.className = failCount > 0 ? 'fail-count has-fail' : 'fail-count';
    }
  }

  /* Mirror test results onto rows already in the table, as the server just did. */
  function applyResultsToRows(results, opts) {
    var byAddr = {};
    allRows.forEach(function (row) { byAddr[row.dataset.addr] = row; });
    results.forEach(function (r) {
      if (!r.address || r.error_kind === 'invalid') return;
      var row = byAddr[r.address];
      if (row) setRowStatus(row, r.ok, r.fail_count);
    });
    if (opts && opts.quiet) return;
    refreshStats();
    render(currentPage);
  }

  /* Test table rows in one request (the server tests them in parallel);
     resolves with one result per row, or null on a request error. */
  function testRows(rows) {
    var btns = rows.map(function (row) { return row.querySelector('.test-btn'); });
    btns.forEach(function (btn) { if (btn) { btn.classList.add('testing'); btn.disabled = true; } });
    var text = rows.map(function (row) { return row.dataset.raw || row.dataset.addr; }).join('\n');
    return requestTest(text)
      .then(function (data) {
        var results = data.results || [];
        if (results.length !== rows.length) throw new Error('session');
        applyResultsToRows(results, { quiet: true });
        rows.forEach(function (row, i) { setRowNote(row, results[i]); });
        return results;
      })
      .then(null, function (e) {
        showToast(t('test.err.' + (e.message === 'network' ? 'network' : 'session')), true);
        return null;
      })
      .then(function (results) {
        btns.forEach(function (btn) { if (btn) { btn.classList.remove('testing'); btn.disabled = false; } });
        return results;
      });
  }

  function testRow(row) {
    return testRows([row]).then(function (results) { return results && results[0]; });
  }

  /* Latency (or the error) next to the status, so a list test leaves a trace on each row. */
  function setRowNote(row, r) {
    var status = row.querySelector('.status');
    if (!status) return;
    var note = row.querySelector('.status-note');
    if (!note) {
      note = document.createElement('span');
      note.className = 'status-note';
      status.parentNode.appendChild(note);
    }
    note.textContent = r.ok ? r.latency_ms + ' ms' : '';
    status.parentNode.title = r.ok
      ? (r.latency_ms + ' ms · IP ' + (r.ip || '—'))
      : testErrorText(r);
  }

  function testRowProxy(btn) {
    var row = btn.closest('tr');
    if (!row || btn.classList.contains('testing')) return;
    testRow(row).then(function (r) {
      if (!r) return;
      refreshStats();
      render(currentPage);
      if (r.ok) {
        showToast(t('test.toastOk', [row.dataset.addr, r.latency_ms, r.ip || '—']));
      } else {
        showToast(t('test.toastFail', [row.dataset.addr, testErrorText(r)]), true);
      }
    });
  }

  /* List test: rows are tested in parallel batches, so every
     batch updates as soon as its results are in. Browsers open only ~6
     connections to one server, so instead of one request per proxy the rows
     go in batches: LIST_TEST_PARALLEL batches of LIST_TEST_BATCH proxies at
     once, i.e. up to 50 proxies tested at the same time. */
  var LIST_TEST_BATCH = 10;
  var LIST_TEST_PARALLEL = 5;
  var listTest = null;

  function updateListTestButton() {
    var btn = $('listTestBtn');
    var label = $('listTestLabel');
    if (!btn || !label) return;
    if (listTest) {
      btn.classList.add('busy');
      label.textContent = t('list.testing', [listTest.done, listTest.total]) + ' · ' + t('list.stop');
    } else {
      btn.classList.remove('busy');
      label.textContent = t('list.testAll');
    }
  }

  function runListTest(rows) {
    if (listTest) {
      listTest.stopped = true;
      return;
    }
    if (!rows.length) {
      showToast(t('list.empty'), true);
      return;
    }
    var state = listTest = { queue: rows.slice(), total: rows.length, done: 0, passed: 0, failed: 0, stopped: false };
    updateListTestButton();

    function worker() {
      if (state.stopped || !state.queue.length) return Promise.resolve();
      var batch = state.queue.splice(0, LIST_TEST_BATCH);
      return testRows(batch).then(function (results) {
        if (!results) { state.stopped = true; return; } // one toast, not one per batch
        state.done += results.length;
        results.forEach(function (r) { if (r.ok) state.passed++; else state.failed++; });
        refreshStats();
        updateListTestButton();
        return worker();
      });
    }

    var workers = [];
    var batches = Math.ceil(rows.length / LIST_TEST_BATCH);
    for (var i = 0; i < Math.min(LIST_TEST_PARALLEL, batches); i++) workers.push(worker());
    Promise.all(workers).then(function () {
      listTest = null;
      updateListTestButton();
      render(currentPage);
      showToast(t(state.stopped ? 'list.stopped' : 'list.done', [state.passed, state.failed]), state.failed > 0 && state.passed === 0);
    });
  }

  function testAllListed() {
    runListTest(allRows);
  }

  function testSelectedProxies() {
    var rows = allRows.filter(function (row) { return selected.has(row.dataset.addr); });
    if (!rows.length && !listTest) {
      showToast(t('toast.noneSelected'), true);
      return;
    }
    runListTest(rows);
  }

  function fillTestFromList() {
    var raws = allRows.map(function (row) { return row.dataset.raw || row.dataset.addr; });
    $('testInput').value = raws.join('\n');
    $('testInput').focus();
  }

  function cell(tr, content, className) {
    var td = document.createElement('td');
    if (className) td.className = className;
    if (content instanceof Node) td.appendChild(content); else td.textContent = content;
    tr.appendChild(td);
    return td;
  }

  function renderTestResults(data) {
    var results = data.results || [];
    lastTestResults = results;
    var body = $('testResultBody');
    body.textContent = '';

    results.forEach(function (r, i) {
      var tr = document.createElement('tr');
      cell(tr, String(i + 1), 'col-num');

      var code = document.createElement('code');
      code.textContent = r.address || r.input;
      code.title = r.input;
      cell(tr, code);

      var status = document.createElement('span');
      status.className = 'status ' + (r.ok ? 'status-alive' : 'status-dead');
      var dot = document.createElement('span');
      dot.className = 'status-dot';
      status.appendChild(dot);
      status.appendChild(document.createTextNode(r.ok ? t('test.pass') : t('test.fail')));
      cell(tr, status);

      cell(tr, r.latency_ms != null ? r.latency_ms + ' ms' : '—', 'num');
      var ip = document.createElement('code');
      ip.textContent = r.ip || '—';
      cell(tr, ip);
      cell(tr, r.ok ? '' : testErrorText(r), 'detail');
      body.appendChild(tr);
    });

    var passed = results.filter(function (r) { return r.ok; }).length;
    // Only numbers go into the markup, so innerHTML is safe here.
    var html = t('test.summary', [
      '<span class="good">' + passed + '</span>',
      '<span class="bad">' + (results.length - passed) + '</span>',
      results.length
    ]);
    if (data.truncated) html += ' · ' + t('test.truncated', [Number(data.limit)]);
    $('testSummary').innerHTML = html;
    $('testResults').hidden = false;
  }

  function runBulkTest() {
    if (testBusy) { showToast(t('test.busy'), true); return; }
    var text = $('testInput').value || '';
    var count = text.split('\n').filter(function (l) {
      var s = l.trim();
      return s && s.charAt(0) !== '#';
    }).length;
    if (!count) {
      showToast(t('test.nothing'), true);
      $('testInput').focus();
      return;
    }

    var btn = $('testRunBtn');
    testBusy = true;
    btn.disabled = true;
    btn.classList.add('busy');
    $('testRunLabel').textContent = t('test.running', [count]);

    requestTest(text)
      .then(function (data) {
        renderTestResults(data);
        applyResultsToRows(data.results || []);
        offerToAddPassed();
      })
      .catch(function (e) {
        showToast(t('test.err.' + (e.message === 'network' ? 'network' : 'session')), true);
      })
      .then(function () {
        testBusy = false;
        btn.disabled = false;
        btn.classList.remove('busy');
        $('testRunLabel').textContent = t('test.run');
      });
  }

  function passedInputs() {
    return lastTestResults.filter(function (r) { return r.ok; }).map(function (r) { return r.input; });
  }

  function copyPassedProxies() {
    var list = passedInputs();
    if (!list.length) { showToast(t('test.noPassed'), true); return; }
    copyText(list.join('\n'))
      .then(function () { showToast(t('test.copied', [list.length])); })
      .catch(function () { showToast(t('toast.copyFailed'), true); });
  }

  /* Passed proxies that are not in the list yet, one per address. */
  function newPassedInputs() {
    var known = {};
    allRows.forEach(function (row) { known[row.dataset.addr] = true; });
    var out = [];
    lastTestResults.forEach(function (r) {
      if (!r.ok || !r.address || known[r.address]) return;
      known[r.address] = true;
      out.push(r.input);
    });
    return out;
  }

  function offerToAddPassed() {
    var list = newPassedInputs();
    if (!list.length) return;
    confirmAction({
      title: t('test.addTitle'),
      message: t('test.addPrompt', [list.length]),
      okLabel: t('test.addOk'),
      danger: false
    }).then(function (ok) {
      if (ok) submitForm('append', list.join('\n'));
    });
  }

  function addPassedProxies() {
    var list = passedInputs();
    if (!list.length) { showToast(t('test.noPassed'), true); return; }
    submitForm('append', list.join('\n'));
  }

  function getServerGrafanaUrl() {
    var btn = $('monitoringBtn');
    return (btn && btn.getAttribute('data-server-grafana')) ? btn.getAttribute('data-server-grafana').trim() : '';
  }

  function getSavedGrafanaUrl() {
    try {
      var local = localStorage.getItem(STORAGE_GRAFANA_URL);
      if (local !== null) return local;
    } catch (e) {}
    return getServerGrafanaUrl();
  }

  function updateMonitoringUI() {
    var editBtn = $('editMonitoringBtn');
    if (!editBtn) return;
    var url = getSavedGrafanaUrl();
    if (url) {
      editBtn.removeAttribute('hidden');
    } else {
      editBtn.setAttribute('hidden', '');
    }
  }

  function handleMonitoringClick() {
    var url = getSavedGrafanaUrl();
    if (url) {
      window.open(url, '_blank', 'noopener');
    } else {
      openMonitoringModal(true);
    }
  }

  function openMonitoringModal(focusInput) {
    var dlg = $('monitoringDialog');
    if (!dlg) return;
    var url = getSavedGrafanaUrl();
    var input = $('grafanaUrlInput');
    var clearBtn = $('clearMonitoringBtn');
    var resetBtn = $('resetMonitoringBtn');
    if (input) input.value = url;
    var localVal = null;
    try {
      localVal = localStorage.getItem(STORAGE_GRAFANA_URL);
    } catch (e) {}
    if (clearBtn) {
      if (url) {
        clearBtn.removeAttribute('hidden');
      } else {
        clearBtn.setAttribute('hidden', '');
      }
    }
    if (resetBtn) {
      if (localVal !== null && getServerGrafanaUrl()) {
        resetBtn.removeAttribute('hidden');
      } else {
        resetBtn.setAttribute('hidden', '');
      }
    }
    if (typeof dlg.showModal === 'function') {
      dlg.showModal();
      if (focusInput && input) input.focus();
    }
  }

  function closeMonitoringModal() {
    var dlg = $('monitoringDialog');
    if (dlg && typeof dlg.close === 'function') {
      dlg.close();
    }
  }

  function saveMonitoringUrl(e) {
    if (e && typeof e.preventDefault === 'function') e.preventDefault();
    var input = $('grafanaUrlInput');
    if (!input) return;
    var url = (input.value || '').trim();
    if (!url) return;
    if (!/^https?:\/\//i.test(url)) {
      showToast(t('monitoring.invalidUrl'), true);
      return;
    }
    try {
      localStorage.setItem(STORAGE_GRAFANA_URL, url);
    } catch (err) {}
    updateMonitoringUI();
    closeMonitoringModal();
    showToast(t('monitoring.urlSaved'));
    window.open(url, '_blank', 'noopener');
  }

  function clearMonitoringUrl() {
    try {
      localStorage.setItem(STORAGE_GRAFANA_URL, '');
    } catch (e) {}
    var input = $('grafanaUrlInput');
    if (input) input.value = '';
    updateMonitoringUI();
    closeMonitoringModal();
    showToast(t('monitoring.urlCleared'));
  }

  function resetMonitoringUrl() {
    try {
      localStorage.removeItem(STORAGE_GRAFANA_URL);
    } catch (e) {}
    var fallback = getServerGrafanaUrl();
    var input = $('grafanaUrlInput');
    if (input) input.value = fallback;
    updateMonitoringUI();
    closeMonitoringModal();
    showToast(t('monitoring.urlReset'));
  }

  function toggleMonitoringHelp() {
    var content = $('monitoringHelpContent');
    var btn = $('toggleMonitoringHelpBtn');
    if (!content) return;
    content.hidden = !content.hidden;
    if (btn) btn.classList.toggle('expanded', !content.hidden);
  }

  function setupRowClicks() {
    for (var i = 0; i < allRows.length; i++) {
      allRows[i].addEventListener('click', function (e) {
        if (e.target.closest('input, button, a, code, textarea, select')) return;
        var cb = this.querySelector('.row-checkbox');
        if (!cb) return;
        cb.checked = !cb.checked;
        handleRowCheckboxChange(cb);
      });
    }
  }

  function init() {
    allRows = rowsFromDom();
    setupRowClicks();
    $('paginationPages').addEventListener('click', function (e) {
      var btn = e.target.closest('button[data-page]');
      if (btn) render(parseInt(btn.dataset.page, 10));
    });
    document.addEventListener('keydown', function (e) {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        $('searchInput').focus();
        $('searchInput').select();
      }
    });
    var monDlg = $('monitoringDialog');
    if (monDlg) {
      monDlg.addEventListener('click', function (e) {
        if (e.target === monDlg) monDlg.close();
      });
    }
    var sizeSelect = $('pageSizeSelect');
    if (sizeSelect) sizeSelect.value = pageSizeChoice;
    applyTranslations();
    applyThemeState();
    updateSelectionUI();
    updateMonitoringUI();
    render(1);
  }

  window.render = render;
  window.setPageSize = setPageSize;
  window.toggleTheme = toggleTheme;
  window.setLanguage = setLanguage;
  window.handleRowCheckboxChange = handleRowCheckboxChange;
  window.toggleSelectAll = toggleSelectAll;
  window.selectAllFiltered = selectAllFiltered;
  window.clearAllSelection = clearAllSelection;
  window.copySelectedProxies = copySelectedProxies;
  window.exportSelectedProxies = exportSelectedProxies;
  window.deleteSelectedProxies = deleteSelectedProxies;
  window.copyRowProxy = copyRowProxy;
  window.deleteRowProxy = deleteRowProxy;
  window.quickAddProxy = quickAddProxy;
  window.submitBulkUpload = submitBulkUpload;
  window.submitRawEditor = submitRawEditor;
  window.toggleBulkEditor = toggleBulkEditor;
  window.switchBulkTab = switchBulkTab;
  window.testRowProxy = testRowProxy;
  window.testAllListed = testAllListed;
  window.testSelectedProxies = testSelectedProxies;
  window.fillTestFromList = fillTestFromList;
  window.runBulkTest = runBulkTest;
  window.copyPassedProxies = copyPassedProxies;
  window.addPassedProxies = addPassedProxies;
  window.handleMonitoringClick = handleMonitoringClick;
  window.openMonitoringModal = openMonitoringModal;
  window.closeMonitoringModal = closeMonitoringModal;
  window.saveMonitoringUrl = saveMonitoringUrl;
  window.clearMonitoringUrl = clearMonitoringUrl;
  window.resetMonitoringUrl = resetMonitoringUrl;
  window.toggleMonitoringHelp = toggleMonitoringHelp;

  Object.defineProperty(window, 'currentPage', {
    get: function () { return currentPage; },
    configurable: true
  });

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', init);
  } else {
    init();
  }
})();
