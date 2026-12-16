# Trouble list: dashboard Astro (lanjut besok)

Status per 2026-12-11. Dashboard baru (Astro, `web/`) + JSON API (`src/metrics.rs`, `src/web.rs`) udah ke-build dan dites lewat curl + screenshot headless Chrome. **Belum di-commit**: sebagian file udah ke-stage (`git rm src/dashboard`, file baru), sebagian belum.

## Belum dites

- [x] **`docker build` / `docker compose up --build`** — dicoba 2026-12-14: build sukses, container `healthy`, `/metrics` 200, `/login` 200, `/admin` 303 ke `/login` (auth aktif). 182 proxy kebaca dari `data/proxies.txt`. Yang perlu dicek:
  - stage `node:22-bookworm-slim` jalan `npm ci` (butuh `web/package-lock.json` ikut ke-commit)
  - `COPY --from=web /web/dist ./web/dist` sebelum `cargo build --release`, terus `/admin` di container nampilin dashboard, bukan "not built"
  - healthcheck `curl /metrics` tetap jalan
- [ ] **Klik-klik manual di browser.** Selama ini cuma screenshot halaman awal. Yang belum dicoba:
  - dialog Tambah / Ubah, termasuk tombol "Tes dulu"
  - Bulk upload: mode Tambahkan vs Ganti seluruh daftar, pilih file `.txt`, "Tes daftar ini", "Ambil yang lolos saja"
  - Tes semua + progress bar + tombol Batal
  - aksi multi-pilih: tes, salin, ekspor `.txt`, hapus
  - ganti mode rotasi, ganti bahasa ID/EN, ganti tema
- [ ] **Halaman login** (`/login`, termasuk `?error=1`), logout, dan redirect waktu session habis (API balikin 401, halaman pindah ke `/login`).
- [ ] **Tema light**: semua screenshot pakai dark.
- [ ] **Mobile / layar sempit** (< 900px): sidebar slide-in, tabel scroll horizontal.
- [ ] **Embed Grafana beneran**: belum dites ke Grafana yang hidup. Cek kiosk mode, `theme=` ngikutin tema dashboard, dan URL override yang disimpan di localStorage.

## Masalah yang udah diketahui

- [x] **Full SQLite** (2026-12-15) — proxies, health state, dan mode rotasi sekarang disimpan di `data/gyroxide.db` (`DATABASE_PATH`); `proxies.txt`/`settings.json` tidak ditulis lagi. File lama diimpor sekali saat start pertama dengan DB kosong (marker `legacy_import_done`), termasuk `rotation_mode` dari `settings.json`. Yang masih perlu dicek manual: klik-klik dialog dashboard tetap jalan (tambah/ubah/hapus/tes/bulk) setelah migrasi ini.

- [ ] **Perubahan API yang nggak kompatibel lagi.** `POST /api/proxies` sekarang balikin JSON (dulu HTML). `POST /admin`, `/admin/test`, `/admin/settings` udah dihapus. Cek apakah ada script/bot yang masih manggil endpoint lama.
- [ ] **Grafana nolak di-embed** kalau `GF_SECURITY_ALLOW_EMBEDDING` belum `true`. Selain itu, cookie login Grafana di iframe bisa keblok sebagai third-party cookie kalau beda origin. Opsinya: anonymous viewer, reverse proxy Grafana di origin yang sama, atau cukup pakai tombol "Buka di Grafana".
- [x] **Parser proxy terlalu longgar** — `ProxyEntry::parse` sekarang wajib port eksplisit (> 0) dan host valid (IP, `localhost`, atau domain). Baris kayak `bad line` / `1.2.3.4` (tanpa port) ditolak. Dites di `mod tests` dalam `src/proxy_manager.rs`.
- [ ] **Batal tes cuma berhenti di browser.** Batch yang udah kekirim tetap jalan di server sampai selesai (maks. 10 proxy × `TEST_TIMEOUT_SECS`). Untuk sekarang masih oke, tapi "Tes semua" di list ribuan proxy bakal bikin banyak request.
- [x] **Edit/hapus nyocokin teks baris persis** (`trim()`) — pesan errornya sekarang: "proxy not found in the list; proxies.txt may have changed — reload the page and try again".
- [ ] **Hasil "Tes terakhir" cuma disimpan di memori browser**: hilang kalau halaman di-refresh. Kalau mau permanen, simpan `last_test` di `ProxyEntry`, terus kirim lewat `/api/state`.
- [ ] `npm install` ngasih warning dari `npm audit`, belum dicek.
- [ ] Line ending: file baru ditulis LF, git ngasih warning LF→CRLF. Samain sama konvensi repo sebelum commit.

## Catatan cara jalanin

```bash
# dashboard
cd web && npm install && npm run build      # hasil di web/dist
npm run dev                                 # :4321, API diproxy ke :49152 (ganti: GYROXIDE_URL=...)

# server (embed web/dist waktu compile; build ulang setelah npm run build)
cargo build --release
```

> Di Windows: matiin `gyroxide.exe` yang lagi jalan sebelum `cargo build`. Kalau nggak, build gagal dengan "Access is denied" karena file exe-nya masih kekunci.
