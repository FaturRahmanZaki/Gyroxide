# Trouble list: dashboard Astro (lanjut besok)

Status per 2026-12-11. Dashboard baru (Astro, `web/`) + JSON API (`src/metrics.rs`, `src/web.rs`) udah ke-build dan dites lewat curl + screenshot headless Chrome. **Belum di-commit**: sebagian file udah ke-stage (`git rm src/dashboard`, file baru), sebagian belum.

## Belum dites

- [ ] **`docker build` / `docker compose up --build`** belum dicoba sama sekali. Yang perlu dicek:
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

- [ ] **Perubahan API yang nggak kompatibel lagi.** `POST /api/proxies` sekarang balikin JSON (dulu HTML). `POST /admin`, `/admin/test`, `/admin/settings` udah dihapus. Cek apakah ada script/bot yang masih manggil endpoint lama.
- [ ] **Grafana nolak di-embed** kalau `GF_SECURITY_ALLOW_EMBEDDING` belum `true`. Selain itu, cookie login Grafana di iframe bisa keblok sebagai third-party cookie kalau beda origin. Opsinya: anonymous viewer, reverse proxy Grafana di origin yang sama, atau cukup pakai tombol "Buka di Grafana".
- [ ] **Parser proxy terlalu longgar** (udah ada dari sebelumnya, `ProxyEntry::parse`). Teks kayak `bad line` diterima sebagai host `bad`, port 3128. Bulk upload jadi bisa masukin sampah. Pertimbangin validasi host (IP/domain) + port wajib.
- [ ] **Batal tes cuma berhenti di browser.** Batch yang udah kekirim tetap jalan di server sampai selesai (maks. 10 proxy × `TEST_TIMEOUT_SECS`). Untuk sekarang masih oke, tapi "Tes semua" di list ribuan proxy bakal bikin banyak request.
- [ ] **Edit/hapus nyocokin teks baris persis** (`trim()`). Kalau `proxies.txt` diubah dari luar di antara load dan klik, hasilnya error "proxy not found". User tinggal klik Muat ulang. Mungkin perlu pesan yang lebih jelas.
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
