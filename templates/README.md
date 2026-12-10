# Template MizCast Studio — Scene Collection, Profile & Preset MizTiktok

Paket siap impor untuk MizCast Studio (fork OBS Studio 33) dari Mizui Studio.
Ada dua varian: **TikTok Vertikal 1080×1920** dan **Horizontal 1920×1080**,
masing-masing berisi scene *Starting Soon*, *Live (TikTok)*, *BRB*, dan
*Ending* bernuansa ungu-hitam Mizui dengan teks bahasa Indonesia.

## Isi folder

| File | Fungsi |
| --- | --- |
| `MizCast-TikTok-Vertikal.json` | Scene collection vertikal 1080×1920 |
| `MizCast-Horizontal.json` | Scene collection horizontal 1920×1080 |
| `profile/MizCast-TikTok-Vertikal/basic.ini` | Profile 1080×1920, 30 fps |
| `profile/MizCast-Horizontal/basic.ini` | Profile 1920×1080, 60 fps |
| `MizTiktok-Overlay-Preset.json` | Daftar overlay MizTiktok + pola URL-nya |
| `MizTiktok-Browser-Docks.json` | Preset Custom Browser Dock (dashboard + chat MizTiktok) |

## Urutan impor yang benar (penting)

Resolusi canvas ditentukan oleh **profile**, bukan scene collection. Jadi
impor dan aktifkan profile dulu, baru scene collection pasangannya:

1. **Profile → Import** → pilih folder `profile/MizCast-TikTok-Vertikal`
   (atau `profile/MizCast-Horizontal`), lalu aktifkan profile itu lewat
   menu **Profile**.
2. **Scene Collection → Import** → pilih `MizCast-TikTok-Vertikal.json`
   (atau `MizCast-Horizontal.json`), lalu aktifkan lewat menu
   **Scene Collection**.

Jangan mencampur pasangan (mis. profile horizontal + collection vertikal):
tata letak scene akan diskalakan relatif dan hasilnya tidak seperti desain
awalnya. Bila terlanjur, aktifkan pasangan yang benar lalu impor ulang.

## Setelah impor — checklist penyesuaian

1. **Ganti `@usernamekamu`** pada teks pill di scene Starting Soon & Ending
   (klik dua kali source teksnya), dan sesuaikan judul/subjudul bila mau.
2. **Font**: teks memakai *Plus Jakarta Sans*. Bila belum terpasang di PC,
   Windows akan menggantinya dengan font lain — pasang font-nya atau ganti
   font pada source teks.
3. **Game/Window Capture**: di scene Live ada placeholder *Game Capture*
   dan *Window Capture* yang **sengaja dimatikan dan belum memilih jendela**
   (supaya tidak menangkap layar yang salah). Klik source-nya → Properties
   → pilih game/jendela kamu → nyalakan ikon mata. Setelah itu sembunyikan
   teks *Petunjuk Capture*.
4. **Overlay MizTiktok**: jalankan aplikasi MizTiktok, lalu ganti session
   pada URL Browser Source (lihat bagian berikut). Tanpa ini overlay tidak
   menerima event live.
5. **Safe zone**: nyalakan source *Safe Zone …* di scene Live untuk melihat
   area yang tertutup UI TikTok, atur posisi elemen penting di luar area
   merah, lalu **matikan lagi sebelum live**.
6. **Encoder**: profile memakai x264 `veryfast` (aman di hampir semua PC).
   Bila punya GPU NVIDIA/AMD/Intel, ganti di **Settings → Output** ke
   NVENC/AMF/QSV agar CPU lebih ringan. Bitrate awal: vertikal 6000 kbps,
   horizontal 8000 kbps — sesuaikan dengan kecepatan upload kamu.
7. **Audio**: profile tidak memaksa perangkat audio tertentu; atur mikrofon
   dan audio desktop di **Settings → Audio** seperti biasa.

## Mengganti URL overlay MizTiktok (wajib)

Overlay MizTiktok berjalan lokal di PC yang sama:

- Dashboard: `http://localhost:3001/dashboard`
- Overlay Browser Source: `http://localhost:3001/overlay/<nama>/?session=…&port=3005`
- Engine event: `ws://localhost:3005`

Setiap instalasi MizTiktok punya **session** sendiri, jadi URL di template
memakai penampung `GANTI_DENGAN_SESSION_DARI_COPY_URL_MIZTIKTOK`. Cara
menggantinya:

1. Buka MizTiktok → tab **Overlay Asset** (atau **Test Overlay**) → klik
   **Copy URL** pada overlay yang diinginkan (mis. *Alert Box*).
2. Di MizCast, klik dua kali Browser Source *MizTiktok Alert Box* → hapus
   URL lama → tempel URL hasil Copy → OK.
3. Ulangi untuk Browser Source MizTiktok lain yang kamu pakai
   (*Chat*, dan *Starting/BRB/Ending* opsional).

Alternatif cepat: cukup ganti bagian `session=…` pada URL yang sudah ada
dengan session dari URL hasil Copy; nama overlay dan `port=3005` tetap.

Overlay yang sudah terpasang di template: `alertbox` (nyala, layar penuh),
`dockchat` (mati, opsional), serta `starting`/`brb`/`ending` (mati,
opsional — nyalakan bila ingin layar animasi MizTiktok menggantikan teks
bawaan, lalu sembunyikan teks/pill di scene itu). Daftar overlay lain yang
tersedia ada di `MizTiktok-Overlay-Preset.json`; untuk memakainya, duplikat
Browser Source yang ada lalu ganti `<nama>` pada URL-nya. Tambahkan
`&theme=neon` (atau `sakura`/`gold`/`pixel`/`minimal`) untuk tema lain, dan
`&demo=1` untuk pratinjau tanpa live. Untuk overlay bersuara seperti
`soundalert`, aktifkan **Control audio via OBS** pada Browser Source-nya.

## Safe zone TikTok (vertikal)

Panduan merah semi-transparan di scene *Live TikTok* menandai perkiraan area
yang tertutup antarmuka TikTok saat ditonton di HP:

- **Atas (±200 px)**: bilah pencarian, tab Following/LIVE, nama host.
- **Bawah (±430 px)**: caption, username, kolom komentar, tombol hadiah.
- **Kanan (±210 px, mulai ±860 px dari atas)**: tombol like/komentar/share.

Jaga wajah, teks penting, dan elemen gameplay utama di luar area itu.
Posisi persisnya bisa sedikit berbeda antarperangkat/versi aplikasi, jadi
anggap ini panduan kasar, bukan ukuran resmi. Di varian horizontal, panduan
menandai margin aman tepi layar (±5% kiri/kanan, ±54 px atas/bawah).

## Custom Browser Dock MizTiktok

`MizTiktok-Browser-Docks.json` berisi preset dua dock (dashboard + chat)
dalam format yang sama dengan yang disimpan OBS
(`[{"title": …, "url": …, "uuid": …}]`). OBS tidak menyediakan impor file
untuk dock, jadi tambahkan manual:

1. Menu **Docks → Custom Browser Docks…**
2. Tambah baris: Dock Name `MizTiktok Dashboard`,
   URL `http://localhost:3001/dashboard`.
3. Tambah baris: Dock Name `MizTiktok Chat`, URL hasil **Copy URL** overlay
   `dockchat` dari MizTiktok (session-nya harus session kamu).
4. Klik **Apply**, lalu atur posisi dock-nya. Dock juga bisa dimatikan/
   dinyalakan lewat menu **Docks**.

## Catatan teknis

- Scene collection ditulis mengikuti format OBS 33 (termasuk koordinat
  relatif `pos_rel`/`scale_rel`/`bounds_rel` dan `version: 2`), jadi aman
  dibuka di MizCast/OBS 33 dan tata letaknya diskalakan dengan benar bila
  resolusi canvas berubah.
- Source teks memakai `text_gdiplus` (Windows). Di macOS/Linux source teks
  itu tidak tersedia dan akan tampil sebagai source hilang; buat ulang
  dengan Text (FreeType 2) bila perlu.
- Game/Window Capture adalah source khusus Windows.
- Template belum menyertakan stream key/layanan streaming apa pun; atur di
  **Settings → Stream** sesuai platform tujuan (mis. TikTok Live lewat
  stream key dari TikTok Live Studio/akses RTMP bila akunmu memilikinya).
