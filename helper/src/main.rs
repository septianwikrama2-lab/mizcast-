//! mizcast-helper — helper CLI MizCast Studio (std-only, tanpa crate eksternal).
//!
//! Subcommand:
//!   check     Cek kesehatan MizTiktok (HTTP :3001 + WebSocket :3005)
//!   overlays  Daftar URL overlay MizTiktok untuk Browser Source
//!   backup    Backup rekursif folder config MizCast/OBS ke folder bertanggal
//!   help      Bantuan
//!
//! Semua pesan berbahasa Indonesia. Exit code: 0 = sukses/sehat,
//! 1 = gagal/tidak sehat, 2 = cara pakai salah.

use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_HTTP_PORT: u16 = 3001;
const DEFAULT_WS_PORT: u16 = 3005;
const CONNECT_TIMEOUT: Duration = Duration::from_millis(2000);
const IO_TIMEOUT: Duration = Duration::from_millis(3000);

/// Daftar overlay MizTiktok yang terverifikasi dari project
/// `miztiktok/project/ui/publicdashboard/overlay/<nama>/index.html`
/// (disajikan lokal di http://localhost:3001/overlay/<nama>/).
/// Urutan: yang paling umum dipakai dulu, lalu sisanya alfabetis.
const OVERLAYS: &[(&str, &str)] = &[
    ("dockchat", "Chat Box (komentar live)"),
    ("gift", "Notifikasi gift"),
    ("follow", "Alert follow"),
    ("join", "Notifikasi penonton masuk"),
    ("like", "Animasi like"),
    ("share", "Alert share"),
    ("viewer", "Penghitung penonton"),
    ("alertbox", "Alert Box gabungan"),
    ("activity", "Activity Feed"),
    ("hype", "Hype Meter"),
    ("leaderboard", "Leaderboard gift"),
    ("likeboard", "Leaderboard like"),
    ("podium", "Podium Top 3 Gifter"),
    ("goals", "Target/Goals"),
    ("poll", "Polling chat"),
    ("giveaway", "Giveaway picker"),
    ("ticker", "Ticker berjalan"),
    ("hud", "Streamer HUD"),
    ("effects", "Efek layar penuh"),
    ("milestone", "Perayaan milestone"),
    ("timer", "Timer countdown"),
    ("subathon", "Subathon Timer"),
    ("socials", "Rotator sosmed"),
    ("combo", "Gift Combo Counter"),
    ("commands", "Chat Command (!jadwal, dll.)"),
    ("soundalert", "Sound Alert"),
    ("webcam", "Frame webcam + nameplate"),
    ("starting", "Scene Starting Soon"),
    ("brb", "Scene BRB / istirahat"),
    ("ending", "Scene Ending / penutup"),
    ("dock", "Dock OBS"),
    ("absen", "Absen Heart Me"),
    ("branding", "Branding stream"),
    ("clock", "Widget jam"),
    ("cointhon", "Cointhon"),
    ("tts", "Text To Speech"),
];

// ---------------------------------------------------------------------------
// Parsing argumen (fungsi murni, diuji unit test)
// ---------------------------------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Help,
    Version,
    Check {
        host: String,
        http_port: u16,
        ws_port: u16,
    },
    Overlays {
        host: String,
        http_port: u16,
        session: Option<String>,
    },
    Backup {
        source: Option<PathBuf>,
        dest_parent: Option<PathBuf>,
    },
}

/// Parse argumen (tanpa nama program). Err berisi pesan ramah bahasa Indonesia.
fn parse_args(args: &[String]) -> Result<Command, String> {
    let Some(first) = args.first() else {
        return Ok(Command::Help);
    };
    match first.as_str() {
        "help" | "--help" | "-h" => Ok(Command::Help),
        "--version" | "-V" | "version" => Ok(Command::Version),
        "check" => parse_check(&args[1..]),
        "overlays" => parse_overlays(&args[1..]),
        "backup" => parse_backup(&args[1..]),
        other => Err(format!(
            "Subcommand \"{other}\" tidak dikenal.\nJalankan `mizcast-helper help` untuk melihat daftar perintah."
        )),
    }
}

/// Ambil nilai flag `--nama nilai` atau `--nama=nilai`.
fn flag_value(args: &[String], i: &mut usize, name: &str) -> Result<String, String> {
    let arg = &args[*i];
    if let Some(v) = arg.strip_prefix(&format!("{name}=")) {
        if v.is_empty() {
            return Err(format!("Flag {name} butuh nilai, contoh: {name}=3001"));
        }
        return Ok(v.to_string());
    }
    *i += 1;
    match args.get(*i) {
        Some(v) if !v.starts_with("--") => Ok(v.clone()),
        _ => Err(format!("Flag {name} butuh nilai, contoh: {name} 3001")),
    }
}

fn parse_port(raw: &str, flag: &str) -> Result<u16, String> {
    match raw.parse::<u16>() {
        Ok(0) | Err(_) => Err(format!(
            "Port untuk {flag} tidak valid: \"{raw}\" (harus angka 1-65535)."
        )),
        Ok(p) => Ok(p),
    }
}

fn parse_check(args: &[String]) -> Result<Command, String> {
    let mut host = DEFAULT_HOST.to_string();
    let mut http_port = DEFAULT_HTTP_PORT;
    let mut ws_port = DEFAULT_WS_PORT;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--host" || a.starts_with("--host=") {
            host = flag_value(args, &mut i, "--host")?;
        } else if a == "--http-port" || a.starts_with("--http-port=") {
            http_port = parse_port(&flag_value(args, &mut i, "--http-port")?, "--http-port")?;
        } else if a == "--ws-port" || a.starts_with("--ws-port=") {
            ws_port = parse_port(&flag_value(args, &mut i, "--ws-port")?, "--ws-port")?;
        } else {
            return Err(format!(
                "Argumen \"{a}\" tidak dikenal untuk `check`.\nContoh: mizcast-helper check [--host 127.0.0.1] [--http-port 3001] [--ws-port 3005]"
            ));
        }
        i += 1;
    }
    Ok(Command::Check {
        host,
        http_port,
        ws_port,
    })
}

fn parse_overlays(args: &[String]) -> Result<Command, String> {
    let mut host = "localhost".to_string();
    let mut http_port = DEFAULT_HTTP_PORT;
    let mut session: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--host" || a.starts_with("--host=") {
            host = flag_value(args, &mut i, "--host")?;
        } else if a == "--http-port" || a.starts_with("--http-port=") {
            http_port = parse_port(&flag_value(args, &mut i, "--http-port")?, "--http-port")?;
        } else if a == "--session" || a.starts_with("--session=") {
            session = Some(flag_value(args, &mut i, "--session")?);
        } else if !a.starts_with('-') && session.is_none() {
            // Boleh juga: overlays <session>
            session = Some(a.clone());
        } else {
            return Err(format!(
                "Argumen \"{a}\" tidak dikenal untuk `overlays`.\nContoh: mizcast-helper overlays [--session nama-session-kamu]"
            ));
        }
        i += 1;
    }
    Ok(Command::Overlays {
        host,
        http_port,
        session,
    })
}

fn parse_backup(args: &[String]) -> Result<Command, String> {
    let mut positional: Vec<PathBuf> = Vec::new();
    for a in args {
        if a.starts_with('-') {
            return Err(format!(
                "Flag \"{a}\" tidak dikenal untuk `backup`.\nContoh: mizcast-helper backup [folder-config] [folder-tujuan]"
            ));
        }
        positional.push(PathBuf::from(a));
    }
    if positional.len() > 2 {
        return Err(
            "Terlalu banyak argumen untuk `backup`.\nContoh: mizcast-helper backup [folder-config] [folder-tujuan]"
                .to_string(),
        );
    }
    let mut it = positional.into_iter();
    Ok(Command::Backup {
        source: it.next(),
        dest_parent: it.next(),
    })
}

// ---------------------------------------------------------------------------
// Fungsi murni lain: tanggal, ukuran, URL, path default
// ---------------------------------------------------------------------------

/// Ubah detik UNIX epoch (UTC) menjadi (tahun, bulan, hari, jam, menit, detik).
/// Algoritma civil-from-days (Howard Hinnant), tanpa crate tanggal.
fn civil_from_unix(secs: i64) -> (i64, u32, u32, u32, u32, u32) {
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (hh, mm, ss) = (
        (tod / 3600) as u32,
        ((tod % 3600) / 60) as u32,
        (tod % 60) as u32,
    );
    // Geser epoch ke 0000-03-01 agar tahun kabisat jatuh di akhir tahun hitung.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097); // hari dalam era [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // bulan sejak Maret [0, 11]
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32; // [1, 12]
    let year = if m <= 2 { y + 1 } else { y };
    (year, m, d, hh, mm, ss)
}

/// Nama folder backup dari detik UNIX, mis. `mizcast-backup-20261210-183045` (UTC).
fn backup_folder_name(unix_secs: i64) -> String {
    let (y, mo, d, h, mi, s) = civil_from_unix(unix_secs);
    format!("mizcast-backup-{y:04}{mo:02}{d:02}-{h:02}{mi:02}{s:02}")
}

/// Format ukuran file ramah manusia (basis 1024).
fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if value >= 100.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Encode sederhana untuk nilai query session (persen-encode di luar
/// karakter aman URL). Cukup untuk nama session buatan dashboard.
fn url_encode(raw: &str) -> String {
    let mut out = String::new();
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn overlay_url(host: &str, port: u16, name: &str, session: Option<&str>) -> String {
    match session {
        Some(s) => format!(
            "http://{host}:{port}/overlay/{name}/?session={}",
            url_encode(s)
        ),
        None => format!("http://{host}:{port}/overlay/{name}/?session=<session-kamu>"),
    }
}

/// Path config default MizCast/OBS per OS, dari nilai env yang diberikan
/// (dipisah supaya bisa diuji tanpa menyentuh env proses).
/// Windows: `%APPDATA%\obs-studio`, macOS: `~/Library/Application Support/obs-studio`,
/// Linux: `$XDG_CONFIG_HOME/obs-studio` atau `~/.config/obs-studio`.
fn default_config_path(
    os: &str,
    appdata: Option<&str>,
    home: Option<&str>,
    xdg_config: Option<&str>,
) -> Option<PathBuf> {
    match os {
        "windows" => appdata.map(|a| PathBuf::from(a).join("obs-studio")),
        "macos" => home.map(|h| {
            PathBuf::from(h)
                .join("Library")
                .join("Application Support")
                .join("obs-studio")
        }),
        _ => {
            if let Some(x) = xdg_config.filter(|x| !x.is_empty()) {
                Some(PathBuf::from(x).join("obs-studio"))
            } else {
                home.map(|h| PathBuf::from(h).join(".config").join("obs-studio"))
            }
        }
    }
}

fn current_default_config_path() -> Option<PathBuf> {
    default_config_path(
        env::consts::OS,
        env::var("APPDATA").ok().as_deref(),
        env::var("HOME")
            .ok()
            .or_else(|| env::var("USERPROFILE").ok())
            .as_deref(),
        env::var("XDG_CONFIG_HOME").ok().as_deref(),
    )
}

/// Parse baris status HTTP, mis. `HTTP/1.1 200 OK` -> Some(200).
fn parse_http_status(first_line: &str) -> Option<u16> {
    let mut parts = first_line.split_whitespace();
    let version = parts.next()?;
    if !version.starts_with("HTTP/") {
        return None;
    }
    parts.next()?.parse::<u16>().ok()
}

// ---------------------------------------------------------------------------
// check
// ---------------------------------------------------------------------------

fn connect(host: &str, port: u16) -> io::Result<TcpStream> {
    let mut last_err: Option<io::Error> = None;
    // Resolve nama host (localhost bisa jadi ::1 dan/atau 127.0.0.1).
    for addr in (host, port).to_socket_addrs()? {
        match TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT) {
            Ok(stream) => return Ok(stream),
            Err(e) => last_err = Some(e),
        }
    }
    Err(last_err.unwrap_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "alamat tidak ditemukan")
    }))
}

/// HTTP GET sederhana; Ok(Some(kode)) bila server menjawab HTTP,
/// Ok(None) bila connect berhasil tapi jawaban bukan HTTP.
fn http_get_status(host: &str, port: u16, path: &str) -> io::Result<Option<u16>> {
    let mut stream = connect(host, port)?;
    stream.set_read_timeout(Some(IO_TIMEOUT))?;
    stream.set_write_timeout(Some(IO_TIMEOUT))?;
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}:{port}\r\nUser-Agent: mizcast-helper/{VERSION}\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(request.as_bytes())?;
    let mut buf = [0u8; 1024];
    let n = stream.read(&mut buf)?;
    if n == 0 {
        return Ok(None);
    }
    let text = String::from_utf8_lossy(&buf[..n]);
    let first_line = text.lines().next().unwrap_or("");
    Ok(parse_http_status(first_line))
}

fn friendly_connect_error(e: &io::Error) -> String {
    match e.kind() {
        io::ErrorKind::ConnectionRefused => {
            "koneksi ditolak (kemungkinan aplikasi belum jalan)".to_string()
        }
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => {
            "timeout (tidak ada jawaban dalam 2 detik)".to_string()
        }
        _ => e.to_string(),
    }
}

fn cmd_check(host: &str, http_port: u16, ws_port: u16) -> ExitCode {
    println!("Cek kesehatan MizTiktok di {host} ...");
    let mut healthy = true;

    match http_get_status(host, http_port, "/") {
        Ok(Some(code)) => {
            println!(
                "[OK]   HTTP dashboard/overlay (port {http_port}): jalan, menjawab HTTP {code}."
            );
            println!("       Dashboard: http://localhost:{http_port}/dashboard");
        }
        Ok(None) => {
            healthy = false;
            println!(
                "[??]   HTTP (port {http_port}): port terbuka tapi jawaban bukan HTTP. \
                 Mungkin port dipakai aplikasi lain."
            );
        }
        Err(e) => {
            healthy = false;
            println!(
                "[MATI] HTTP dashboard/overlay (port {http_port}): tidak bisa dihubungi — {}.",
                friendly_connect_error(&e)
            );
        }
    }

    match connect(host, ws_port) {
        Ok(stream) => {
            let _ = stream.shutdown(std::net::Shutdown::Both);
            println!(
                "[OK]   WebSocket event (port {ws_port}): bisa di-connect (ws://localhost:{ws_port})."
            );
        }
        Err(e) => {
            healthy = false;
            println!(
                "[MATI] WebSocket event (port {ws_port}): tidak bisa di-connect — {}.",
                friendly_connect_error(&e)
            );
        }
    }

    if healthy {
        println!("Hasil: MizTiktok sehat. Overlay siap dipasang sebagai Browser Source di MizCast.");
        ExitCode::SUCCESS
    } else {
        println!(
            "Hasil: MizTiktok sepertinya belum jalan. Buka aplikasi MizTiktok dulu, \
             lalu jalankan `mizcast-helper check` lagi."
        );
        ExitCode::from(1)
    }
}

// ---------------------------------------------------------------------------
// overlays
// ---------------------------------------------------------------------------

fn cmd_overlays(host: &str, http_port: u16, session: Option<&str>) -> ExitCode {
    println!("URL MizTiktok (tempel sebagai Browser Source di MizCast Studio):");
    println!();
    println!("  Dashboard : http://{host}:{http_port}/dashboard");
    println!("  WebSocket : ws://localhost:{DEFAULT_WS_PORT}  (event live, otomatis dipakai overlay)");
    println!();
    if session.is_none() {
        println!(
            "Catatan: ganti <session-kamu> dengan session dari dashboard MizTiktok, \
             atau jalankan: mizcast-helper overlays --session <session-kamu>"
        );
        println!();
    }
    let width = OVERLAYS.iter().map(|(n, _)| n.len()).max().unwrap_or(0);
    for (name, desc) in OVERLAYS {
        println!(
            "  {name:<width$}  {desc}\n  {:<width$}  {}",
            "",
            overlay_url(host, http_port, name, session)
        );
    }
    ExitCode::SUCCESS
}

// ---------------------------------------------------------------------------
// backup
// ---------------------------------------------------------------------------

#[derive(Default)]
struct CopyStats {
    files: u64,
    dirs: u64,
    bytes: u64,
    skipped: u64,
    errors: Vec<String>,
}

/// Salin rekursif `src` ke `dst` (dst dibuat). Symlink dilewati demi aman
/// (tidak mengikuti link ke luar folder config). Error per-file dicatat
/// dan penyalinan lanjut ke file berikutnya.
fn copy_recursive(src: &Path, dst: &Path, stats: &mut CopyStats) {
    if let Err(e) = fs::create_dir_all(dst) {
        stats
            .errors
            .push(format!("gagal membuat folder {}: {e}", dst.display()));
        return;
    }
    stats.dirs += 1;
    let entries = match fs::read_dir(src) {
        Ok(e) => e,
        Err(e) => {
            stats
                .errors
                .push(format!("gagal membaca folder {}: {e}", src.display()));
            return;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                stats.errors.push(format!("gagal membaca entri: {e}"));
                continue;
            }
        };
        let from = entry.path();
        let to = dst.join(entry.file_name());
        let file_type = match entry.file_type() {
            Ok(t) => t,
            Err(e) => {
                stats
                    .errors
                    .push(format!("gagal memeriksa {}: {e}", from.display()));
                continue;
            }
        };
        if file_type.is_symlink() {
            stats.skipped += 1;
            continue;
        }
        if file_type.is_dir() {
            copy_recursive(&from, &to, stats);
        } else if file_type.is_file() {
            match fs::copy(&from, &to) {
                Ok(n) => {
                    stats.files += 1;
                    stats.bytes += n;
                }
                Err(e) => stats
                    .errors
                    .push(format!("gagal menyalin {}: {e}", from.display())),
            }
        } else {
            stats.skipped += 1;
        }
    }
}

/// Pilih nama folder backup yang belum ada di `parent` (tambah -2, -3, ...).
fn unique_backup_dir(parent: &Path, base_name: &str) -> PathBuf {
    let first = parent.join(base_name);
    if !first.exists() {
        return first;
    }
    for n in 2..=999 {
        let candidate = parent.join(format!("{base_name}-{n}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    parent.join(format!("{base_name}-{}", std::process::id()))
}

fn cmd_backup(source: Option<PathBuf>, dest_parent: Option<PathBuf>) -> ExitCode {
    let source = match source {
        Some(s) => s,
        None => match current_default_config_path() {
            Some(p) => p,
            None => {
                eprintln!(
                    "Tidak bisa menentukan folder config default di OS ini.\n\
                     Sebutkan manual, contoh: mizcast-helper backup <folder-config> [folder-tujuan]"
                );
                return ExitCode::from(1);
            }
        },
    };
    if !source.exists() {
        eprintln!(
            "Folder config tidak ditemukan: {}\n\
             Pastikan MizCast/OBS pernah dijalankan, atau sebutkan folder yang benar:\n\
             mizcast-helper backup <folder-config> [folder-tujuan]",
            source.display()
        );
        return ExitCode::from(1);
    }
    if !source.is_dir() {
        eprintln!("\"{}\" bukan folder.", source.display());
        return ExitCode::from(1);
    }

    let dest_parent = dest_parent.unwrap_or_else(|| PathBuf::from("."));

    // Cegah backup ke dalam folder sumber sendiri (rekursi tanpa akhir).
    // Dicek SEBELUM folder tujuan dibuat supaya tidak ada efek samping.
    // Bila tujuan belum ada, pakai path absolut leksikal sebagai pendekatan.
    if let Ok(src_canon) = fs::canonicalize(&source) {
        let dst_abs = fs::canonicalize(&dest_parent).unwrap_or_else(|_| {
            if dest_parent.is_absolute() {
                dest_parent.clone()
            } else {
                env::current_dir()
                    .unwrap_or_else(|_| PathBuf::from("."))
                    .join(&dest_parent)
            }
        });
        if dst_abs == src_canon || dst_abs.starts_with(&src_canon) {
            eprintln!(
                "Folder tujuan ({}) ada di dalam folder config yang di-backup. \
                 Pilih folder tujuan di luar folder config.",
                dest_parent.display()
            );
            return ExitCode::from(1);
        }
    }

    if let Err(e) = fs::create_dir_all(&dest_parent) {
        eprintln!(
            "Gagal membuat folder tujuan {}: {e}",
            dest_parent.display()
        );
        return ExitCode::from(1);
    }

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let dest = unique_backup_dir(&dest_parent, &backup_folder_name(now_secs));

    println!("Backup config MizCast/OBS");
    println!("  Dari : {}", source.display());
    println!("  Ke   : {} (cap waktu UTC)", dest.display());

    let mut stats = CopyStats::default();
    copy_recursive(&source, &dest, &mut stats);

    println!(
        "Selesai: {} file, {} folder, total {}.",
        stats.files,
        stats.dirs,
        format_bytes(stats.bytes)
    );
    if stats.skipped > 0 {
        println!(
            "Dilewati: {} entri (symlink/bukan file biasa, demi keamanan).",
            stats.skipped
        );
    }
    if stats.errors.is_empty() {
        println!("Backup tersimpan di: {}", dest.display());
        ExitCode::SUCCESS
    } else {
        eprintln!("Ada {} error saat backup:", stats.errors.len());
        for e in stats.errors.iter().take(20) {
            eprintln!("  - {e}");
        }
        if stats.errors.len() > 20 {
            eprintln!("  ... dan {} error lainnya.", stats.errors.len() - 20);
        }
        eprintln!(
            "Backup sebagian tersimpan di: {} — periksa file yang gagal di atas.",
            dest.display()
        );
        ExitCode::from(1)
    }
}

// ---------------------------------------------------------------------------
// help & main
// ---------------------------------------------------------------------------

fn print_help() {
    println!(
        "\
mizcast-helper {VERSION} — helper MizCast Studio oleh Mizui Studio

Pemakaian:
  mizcast-helper <perintah> [argumen]

Perintah:
  check       Cek kesehatan MizTiktok: HTTP dashboard/overlay (port {DEFAULT_HTTP_PORT})
              dan WebSocket event (port {DEFAULT_WS_PORT}).
              Opsi: --host <host> --http-port <port> --ws-port <port>
  overlays    Tampilkan daftar URL overlay MizTiktok untuk Browser Source.
              Opsi: --session <session> --host <host> --http-port <port>
  backup      Backup folder config MizCast/OBS ke folder bertanggal
              (mizcast-backup-YYYYMMDD-HHMMSS, cap waktu UTC).
              Pemakaian: backup [folder-config] [folder-tujuan]
              Tanpa argumen: config default OS, tujuan folder saat ini.
  help        Tampilkan bantuan ini (juga --help / -h).
  --version   Tampilkan versi.

Contoh:
  mizcast-helper check
  mizcast-helper overlays --session rain123
  mizcast-helper backup
  mizcast-helper backup \"C:\\Users\\rain\\AppData\\Roaming\\obs-studio\" D:\\Backup"
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(Command::Help) => {
            print_help();
            ExitCode::SUCCESS
        }
        Ok(Command::Version) => {
            println!("mizcast-helper {VERSION}");
            ExitCode::SUCCESS
        }
        Ok(Command::Check {
            host,
            http_port,
            ws_port,
        }) => cmd_check(&host, http_port, ws_port),
        Ok(Command::Overlays {
            host,
            http_port,
            session,
        }) => cmd_overlays(&host, http_port, session.as_deref()),
        Ok(Command::Backup {
            source,
            dest_parent,
        }) => cmd_backup(source, dest_parent),
        Err(msg) => {
            eprintln!("{msg}");
            ExitCode::from(2)
        }
    }
}

// ---------------------------------------------------------------------------
// Unit test (fungsi murni)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parse_tanpa_argumen_adalah_help() {
        assert_eq!(parse_args(&[]), Ok(Command::Help));
        assert_eq!(parse_args(&args(&["--help"])), Ok(Command::Help));
        assert_eq!(parse_args(&args(&["help"])), Ok(Command::Help));
    }

    #[test]
    fn parse_check_default_dan_flag() {
        assert_eq!(
            parse_args(&args(&["check"])),
            Ok(Command::Check {
                host: "127.0.0.1".into(),
                http_port: 3001,
                ws_port: 3005,
            })
        );
        assert_eq!(
            parse_args(&args(&["check", "--http-port=3002", "--ws-port", "3006"])),
            Ok(Command::Check {
                host: "127.0.0.1".into(),
                http_port: 3002,
                ws_port: 3006,
            })
        );
        assert!(parse_args(&args(&["check", "--http-port", "abc"])).is_err());
        assert!(parse_args(&args(&["check", "--http-port", "0"])).is_err());
        assert!(parse_args(&args(&["check", "--ngawur"])).is_err());
        assert!(parse_args(&args(&["check", "--host"])).is_err());
    }

    #[test]
    fn parse_overlays_session() {
        assert_eq!(
            parse_args(&args(&["overlays", "--session", "rain123"])),
            Ok(Command::Overlays {
                host: "localhost".into(),
                http_port: 3001,
                session: Some("rain123".into()),
            })
        );
        // Positional session juga boleh.
        assert_eq!(
            parse_args(&args(&["overlays", "rain123"])),
            Ok(Command::Overlays {
                host: "localhost".into(),
                http_port: 3001,
                session: Some("rain123".into()),
            })
        );
    }

    #[test]
    fn parse_backup_posisional() {
        assert_eq!(
            parse_args(&args(&["backup"])),
            Ok(Command::Backup {
                source: None,
                dest_parent: None,
            })
        );
        assert_eq!(
            parse_args(&args(&["backup", "config", "tujuan"])),
            Ok(Command::Backup {
                source: Some(PathBuf::from("config")),
                dest_parent: Some(PathBuf::from("tujuan")),
            })
        );
        assert!(parse_args(&args(&["backup", "a", "b", "c"])).is_err());
        assert!(parse_args(&args(&["backup", "--paksa"])).is_err());
    }

    #[test]
    fn parse_subcommand_tidak_dikenal() {
        assert!(parse_args(&args(&["terbang"])).is_err());
    }

    #[test]
    fn tanggal_dari_epoch() {
        // 0 = 1970-01-01 00:00:00 UTC
        assert_eq!(civil_from_unix(0), (1970, 1, 1, 0, 0, 0));
        // 2026-12-10 18:37:29 UTC (dicek terhadap `date -u`)
        assert_eq!(
            civil_from_unix(1_796_927_849),
            (2026, 12, 10, 18, 37, 29)
        );
        // Hari kabisat: 2024-02-29 12:00:00 UTC
        assert_eq!(
            civil_from_unix(1_709_208_000),
            (2024, 2, 29, 12, 0, 0)
        );
        // Akhir tahun: 2023-12-31 23:59:59 UTC
        assert_eq!(
            civil_from_unix(1_704_067_199),
            (2023, 12, 31, 23, 59, 59)
        );
    }

    #[test]
    fn nama_folder_backup() {
        assert_eq!(
            backup_folder_name(1_796_927_849),
            "mizcast-backup-20261210-183729"
        );
        assert_eq!(backup_folder_name(0), "mizcast-backup-19700101-000000");
    }

    #[test]
    fn format_ukuran() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(format_bytes(200 * 1024), "200 KB");
    }

    #[test]
    fn url_overlay_dan_encode() {
        assert_eq!(
            overlay_url("localhost", 3001, "gift", Some("rain123")),
            "http://localhost:3001/overlay/gift/?session=rain123"
        );
        assert_eq!(
            overlay_url("localhost", 3001, "gift", None),
            "http://localhost:3001/overlay/gift/?session=<session-kamu>"
        );
        assert_eq!(url_encode("a b&c=d"), "a%20b%26c%3Dd");
        assert_eq!(url_encode("rain-1_2.3~"), "rain-1_2.3~");
    }

    #[test]
    fn path_config_default_per_os() {
        assert_eq!(
            default_config_path("windows", Some(r"C:\Users\rain\AppData\Roaming"), None, None),
            Some(PathBuf::from(r"C:\Users\rain\AppData\Roaming").join("obs-studio"))
        );
        assert_eq!(
            default_config_path("linux", None, Some("/home/rain"), None),
            Some(PathBuf::from("/home/rain/.config/obs-studio"))
        );
        assert_eq!(
            default_config_path("linux", None, Some("/home/rain"), Some("/xdg")),
            Some(PathBuf::from("/xdg/obs-studio"))
        );
        assert_eq!(
            default_config_path("macos", None, Some("/Users/rain"), None),
            Some(PathBuf::from(
                "/Users/rain/Library/Application Support/obs-studio"
            ))
        );
        assert_eq!(default_config_path("windows", None, None, None), None);
    }

    #[test]
    fn parse_status_http() {
        assert_eq!(parse_http_status("HTTP/1.1 200 OK"), Some(200));
        assert_eq!(
            parse_http_status("HTTP/1.1 302 Found"),
            Some(302)
        );
        assert_eq!(parse_http_status("bukan http"), None);
        assert_eq!(parse_http_status(""), None);
    }

    #[test]
    fn daftar_overlay_tidak_kosong_dan_unik() {
        assert!(OVERLAYS.len() >= 30);
        let mut names: Vec<&str> = OVERLAYS.iter().map(|(n, _)| *n).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), OVERLAYS.len(), "nama overlay harus unik");
        for (name, _) in OVERLAYS {
            assert!(
                name.chars().all(|c| c.is_ascii_lowercase()),
                "nama overlay harus huruf kecil: {name}"
            );
        }
    }
}
