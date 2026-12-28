# PawCursor 🐾

![PawCursor dengan titik klik di bawah kaki](preview.png)

[Unduh installer Linux Mint (amd64, X11)](https://github.com/Tbktekno/paw-cursor/releases/latest)
Kursor kucing hitam 3D tanpa garis tepi untuk Linux Mint X11. Pusat titik putih di bawah kaki adalah titik klik. Kucing melirik searah gerakan, berkedip, mengayunkan ekor, lalu berlari saat mouse makin cepat. Klik kiri atau kanan menggerakkan kaki di sisi yang sama dari sudut pandang pengguna.

## Instalasi

Cek dengan `echo $XDG_SESSION_TYPE` dan `dpkg --print-architecture`. Paket untuk x11 dan amd64. Buka paket .deb dengan pemasang paket Mint, atau jalankan dari folder unduhan

    sudo apt install ./pawcursor_0.5.1_amd64.deb

Buka PawCursor di menu aplikasi. Buka lagi untuk berhenti. Dari terminal gunakan `pawcursor` tanpa sudo. Jika perlu, hentikan dengan `pkill -x pawcursor`. Matikan dahulu sebelum menghapus dengan `sudo apt remove pawcursor`. Tidak otomatis aktif setelah login.

## Pengembangan

Rust 1.85 dan Cargo. Jalankan `cargo test --release` lalu `cargo run --release`. Gerak di Cat::advance. Model 3D, kamera ortografis, pencahayaan dan detail bulu di src/model.rs.

Aplikasi memakai jendela X11 tanpa area input, XFixes untuk menyembunyikan kursor asli selama koneksi aktif, dan Shape untuk siluet. Tidak mengubah tema sistem. Selama aktif, bentuk penunjuk khusus seperti teks dan resize juga tersembunyi. Sampling sekitar 10 ms bisa melewatkan animasi klik sangat singkat. Kucing bisa terpotong di tepi layar. Belum mendukung Wayland.

Lisensi MIT. Lihat LICENSE dan THIRD_PARTY.

## Gerakan versi 0.4

Kucing berbelok mengikuti arah gerakan. Klik tengah untuk dua kaki, tahan dan geser untuk mencengkeram, putar roda untuk berguling, atau goyangkan mouse cepat bolak-balik untuk membuatnya terjatuh. Kucing mulai tidur setelah empat detik tanpa aktivitas. Klik tengah dan roda memerlukan XInput 2 dengan peristiwa tombol. Tidak ada suara. Untuk merender urutan demo, jalankan `PREVIEW=1 cargo test --release demo` di Linux. Hasilnya 330 frame RGB 96×96 di /tmp/m000.rgb sampai /tmp/m329.rgb.
