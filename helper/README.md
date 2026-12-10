# mizcast-helper

Helper CLI kecil untuk **MizCast Studio** oleh Mizui Studio. Ditulis dengan Rust
**std-only** — tanpa crate eksternal sama sekali (`Cargo.toml` tidak punya
`[dependencies]`), jadi build-nya ringan dan tidak perlu mengunduh apa pun dari
crates.io.

## Perintah

| Perintah | Fungsi |
|---|---|
| `mizcast-helper check` | Cek kesehatan MizTiktok: HTTP dashboard/overlay di port 3001 (dilaporkan kode HTTP-nya) dan WebSocket event di port 3005 (bisa di-connect atau tidak). Kalau MizTiktok mati, pesan error-nya jelas, tidak panik. |
| `mizcast-helper overlays` | Tampilkan daftar URL overlay MizTiktok untuk ditempel sebagai Browser Source di MizCast, plus URL dashboard. |
| `mizcast-helper backup [folder-config] [folder-tujuan]` | Backup rekursif folder config MizCast/OBS ke folder bertanggal `mizcast-backup-YYYYMMDD-HHMMSS`, lalu laporkan jumlah file dan total ukuran. |
| `mizcast-helper help` | Bantuan (juga `--help` / `-h`). |
| `mizcast-helper --version` | Versi. |

Exit code: `0` = sukses/sehat, `1` = gagal atau MizTiktok tidak sehat,
`2` = cara pakai salah. Cocok dipakai di script/batch.

## Contoh pakai

```text
mizcast-helper check
mizcast-helper overlays --session rain123
mizcast-helper backup
mizcast-helper backup "C:\Users\rain\AppData\Roaming\obs-studio" D:\Backup
mizcast-helper check --http-port 3001 --ws-port 3005
```

Catatan:

- `overlays --session <session>`: session diambil dari dashboard MizTiktok
  (`http://localhost:3001/dashboard`). Tanpa `--session`, URL ditampilkan dengan
  penanda `<session-kamu>` yang harus diganti manual.
- `backup` tanpa argumen memakai folder config default per OS dan menyimpan
  hasil backup di folder saat ini:
  - Windows: `%APPDATA%\obs-studio`
  - Linux: `$XDG_CONFIG_HOME/obs-studio` atau `~/.config/obs-studio`
  - macOS: `~/Library/Application Support/obs-studio`
- Cap waktu pada nama folder backup memakai **UTC** (std Rust tidak menyediakan
  zona waktu lokal tanpa crate tambahan). Jadi jamnya bisa berbeda dari jam
  dindingmu, tapi urutan dan keunikannya tetap terjaga. Kalau folder dengan
  nama yang sama sudah ada, ditambah akhiran `-2`, `-3`, dst.
- Symlink di dalam folder config **dilewati** (tidak diikuti) demi keamanan,
  dan jumlahnya dilaporkan. Backup ke folder tujuan yang berada di dalam
  folder config ditolak supaya tidak rekursi tanpa akhir.

## Build

Butuh Rust (rustc + cargo). Tidak ada dependensi yang diunduh.

### Windows

```bat
cd helper
cargo build --release
target\release\mizcast-helper.exe help
```

Untuk target 64-bit standar, toolchain `x86_64-pc-windows-msvc` (bawaan
rustup di Windows) sudah cukup. Hasilnya satu file `.exe` mandiri yang bisa
disalin ke mana saja.

### Linux

```bash
cd helper
cargo build --release
./target/release/mizcast-helper help
```

### Test

```bash
cargo test
```

Unit test mencakup fungsi murni: parsing argumen, konversi tanggal dari UNIX
epoch (termasuk hari kabisat), nama folder backup, format ukuran, pembuatan
URL overlay + persen-encode session, path config default per OS, dan parsing
baris status HTTP.

## Batasan

- `check` hanya memastikan port HTTP menjawab HTTP dan port WebSocket bisa
  di-connect; ia tidak melakukan handshake WebSocket penuh dan tidak memeriksa
  apakah session TikTok Live benar-benar terhubung. Itu tetap dilihat dari
  dashboard MizTiktok.
- `backup` menyalin file apa adanya (bukan zip) dan tidak mengunci file yang
  sedang dipakai MizCast; paling aman jalankan saat MizCast tertutup.
