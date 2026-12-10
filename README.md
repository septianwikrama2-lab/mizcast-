# MizCast Studio

**MizCast Studio by Mizui Studio** — aplikasi streaming dan recording
berbasis [OBS Studio](https://github.com/obsproject/obs-studio) 33.0.3,
dengan identitas Mizui Studio: ikon Ribbon Geometris, tema gelap
ungu-cyan **Yami Mizui**, template TikTok vertikal, dan integrasi
overlay MizTiktok.

> MizCast Studio adalah fork tidak resmi. Proyek ini tidak berafiliasi
> dengan OBS Project. OBS Studio © OBS Project contributors.

## Isi repo

Repo ini **bukan** salinan penuh source OBS. Isinya:

- `patches/mizcast.patch.part*` — seluruh perubahan MizCast di atas OBS
  Studio 33.0.3 (rebrand, tema, ikon, metadata, penonaktifan update
  checker resmi OBS), dipecah beberapa bagian karena batas ukuran push.
  Gabungkan berurutan (`cat patches/mizcast.patch.part* > mizcast.patch`)
  untuk mendapatkan patch utuhnya. Workflow build versi fork lokal
  sengaja tidak masuk patch; workflow repo ini menggantikannya.
- `.github/workflows/mizcast-windows.yaml` — workflow build Windows:
  clone OBS 33.0.3, terapkan patch, build, package.
- `helper/` — helper CLI kecil berbahasa Rust (cek koneksi MizTiktok,
  daftar URL overlay, backup config).
- `templates/` — scene collection + profile siap impor: TikTok
  vertikal 1080×1920 (dengan safe-zone guide), horizontal 1920×1080,
  scene Starting Soon / BRB / Ending, preset overlay MizTiktok.
- `scripts/` — script Lua penanda momen (hotkey timestamp + chapter).

Core tetap C/C++ `libobs` + frontend Qt dari upstream agar ringan dan
kompatibel dengan plugin, encoder, browser source, dan virtual camera
OBS. Rust dipakai hanya untuk helper.

## Build Windows

Build berjalan otomatis di GitHub Actions setiap push ke `main`, atau
manual lewat tab **Actions → MizCast Studio Windows Build → Run
workflow**. Hasilnya artefak `MizCast-Studio-windows-x64-…` berisi zip
portable MizCast Studio, `mizcast-helper.exe`, `templates/`, dan
`scripts/`. Unduh dari halaman run di tab Actions (perlu login GitHub).

Build tidak ditandatangani (unsigned), jadi Windows SmartScreen bisa
memberi peringatan saat pertama dijalankan.

Streaming tetap bisa ke TikTok (Custom RTMP + stream key, format
vertikal), YouTube, Twitch, dan platform RTMP lain. Akses LIVE/RTMP
TikTok tetap mengikuti syarat akun dari TikTok.

## Template

Impor scene collection dari `templates/` lewat menu Scene Collection →
Import, dan profile dari `templates/profile/` lewat Profile → Import.
Preset overlay MizTiktok menunjuk ke `http://localhost:3001`; ganti
parameter `session` dengan nilai dari tombol Copy URL di MizTiktok.
Detailnya ada di `templates/README.md`.

## Lisensi

MizCast Studio adalah fork OBS Studio dan didistribusikan di bawah
**GNU General Public License v2.0 atau yang lebih baru**, sama seperti
upstream. Lihat file `COPYING` di source OBS Studio dan atribusi di
halaman About aplikasi. Source lengkap hasil patch dapat direkonstruksi
dengan menggabungkan `patches/mizcast.patch.part*` lalu menerapkan
patch-nya ke OBS Studio tag `33.0.3`.
