use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

const NAMA: &str = "DIGITAL SOLUTION";
const KOTA: &str = "Tegal, Jawa Tengah";
const TELEPON: &str = "089665046960";
const WA: &str = "6289665046960";

struct Proyek {
    judul: &'static str,
    kategori: &'static str,
    ringkas: &'static str,
    detail: &'static str,
    teknologi: &'static str,
}

// CONTOH: ganti dengan proyek asli.
const PROYEK: &[Proyek] = &[
    Proyek { judul: "Inventori & Kasir Minimarket", kategori: "Desktop", ringkas: "Aplikasi desktop kelola stok dan transaksi.", detail: "Data barang, stok masuk dan keluar, transaksi penjualan, barcode scanner, printer struk serta laporan.", teknologi: "Rust, SQLite" },
    Proyek { judul: "Sistem Informasi Presensi Pegawai", kategori: "Web", ringkas: "Presensi pegawai dengan foto selfie dan GPS.", detail: "Data pegawai, absen masuk dan pulang, foto selfie, validasi lokasi GPS, pengajuan izin dan cuti, serta rekap laporan kehadiran.", teknologi: "Rust, SQLite" },
    Proyek { judul: "Katalog UMKM Tegal", kategori: "Web", ringkas: "Etalase produk usaha lokal.", detail: "Pencarian produk dan tombol pesan lewat WhatsApp.", teknologi: "HTML, CSS, JavaScript" },
    Proyek { judul: "Pengingat Jadwal", kategori: "Aplikasi", ringkas: "Pengingat tugas dari terminal.", detail: "Tambah, tandai selesai, dan simpan ke berkas.", teknologi: "Rust" },
];

fn ikon(kategori: &str) -> &'static str {
    match kategori {
        "Web" => "<rect x='5' y='6' width='22' height='15' rx='2'/><path d='M2 26h28'/>",
        "Desktop" => "<rect x='3' y='4' width='26' height='18' rx='2'/><path d='M16 22v6M10 28h12'/>",
        _ => "<rect x='4' y='4' width='10' height='10' rx='2'/><rect x='18' y='4' width='10' height='10' rx='2'/><rect x='4' y='18' width='10' height='10' rx='2'/><rect x='18' y='18' width='10' height='10' rx='2'/>",
    }
}

fn kartu() -> String {
    PROYEK.iter().map(|p| format!(
        "<details data-k='{}'><summary><svg viewBox='0 0 32 32' aria-hidden='true'>{}</svg><h3>{}</h3><p>{}</p></summary><p>{}</p><p class='tek'>{}</p></details>",
        p.kategori, ikon(p.kategori), p.judul, p.ringkas, p.detail, p.teknologi
    )).collect()
}

fn halaman() -> String {
    include_str!("index.html")
        .replace("{{FOTO}}", include_str!("foto.b64"))
        .replace("{{NAMA}}", NAMA)
        .replace("{{KOTA}}", KOTA)
        .replace("{{TELEPON}}", TELEPON)
        .replace("{{WA}}", WA)
        .replace("{{PROYEK}}", &kartu())
}

fn layani(mut s: TcpStream) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut buf = [0u8; 2048];
    let n = s.read(&mut buf)?;
    let (status, isi) = if buf[..n].starts_with(b"GET / ") {
        ("200 OK", halaman())
    } else {
        ("404 Not Found", "<h1>Halaman tidak ditemukan</h1><a href='/'>Kembali</a>".into())
    };
    write!(s, "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{isi}", isi.len())
}

fn main() -> std::io::Result<()> {
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let server = TcpListener::bind(format!("0.0.0.0:{port}"))?;
    println!("Buka http://localhost:{port}");
    for s in server.incoming().flatten() {
        std::thread::spawn(move || {
            use std::io::ErrorKind::{TimedOut, WouldBlock};
            if let Err(e) = layani(s) {
                // Browser sering membuka koneksi cadangan tanpa mengirim apa pun.
                if !matches!(e.kind(), TimedOut | WouldBlock) {
                    eprintln!("{e}");
                }
            }
        });
    }
    Ok(())
}
