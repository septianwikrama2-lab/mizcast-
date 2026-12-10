# Script MizCast Studio

Script Lua untuk MizCast Studio / OBS Studio (menu **Tools → Scripts**).

## mizcast-marker.lua — Penanda Momen

Tekan hotkey saat ada momen seru; script mencatat timestamp ke file teks
(nomor marker, waktu sejak rekaman/stream dimulai, jam dinding, scene aktif,
label) dan — bila diaktifkan — menyisipkan chapter ke file rekaman.

### Cara pasang

1. Buka **Tools → Scripts**, klik tombol **+**, pilih `mizcast-marker.lua`.
2. Di panel script, isi **File catatan marker (.txt)** (mis.
   `D:\Live\marker.txt`; foldernya harus sudah ada) dan **Label marker**.
3. Buka **Settings → Hotkeys**, cari **"MizCast: Tandai Momen"**, tetapkan
   tombol yang tidak bentrok (mis. **F9**).
4. Mulai rekaman/stream seperti biasa, lalu tekan hotkey setiap ada momen
   yang ingin ditandai. Tombol **"Tandai Momen Sekarang (tes)"** di panel
   script bisa dipakai untuk mencoba tanpa hotkey.

### Contoh isi file catatan

```
#1 | rekaman 00:12:34 | stream 00:12:40 | 2026-12-10 20:15:03 | scene: Live TikTok | Momen seru | chapter: ya
#2 | rekaman 00:31:07 | stream 00:31:13 | 2026-12-10 20:33:36 | scene: Live TikTok | Momen seru | chapter: ya
```

### Catatan

- Chapter hanya tersisip bila output rekaman mendukungnya (mis. format
  Hybrid MP4/MOV); bila tidak, catatan teks tetap ditulis dan kolom chapter
  menandai "tidak didukung output".
- Bila script dimuat di tengah rekaman/stream, hitungan waktu dimulai dari
  saat script dimuat dan ditandai "(perkiraan)".
- Script ini memakai API resmi OBS (`obs_frontend_*`, hotkey frontend,
  `script_properties`/`script_defaults`/`script_update`/`script_load`/
  `script_save`) sesuai dokumentasi scripting OBS 33.
