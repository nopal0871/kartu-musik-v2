# Kartu Musik

Aplikasi pembuat kartu pemutar musik 9:16 berbasis Rust, Leptos, WebAssembly, dan Trunk.

## Fitur
- Dashboard sebagai halaman pertama.
- Membuat project kartu musik dan membuka editor.
- Template iOS menjadi template default dan pilihan pertama.
- Riwayat project disimpan pada `localStorage` browser.
- Data project tidak diunggah ke server.

> Penyimpanan browser bersifat lokal per browser/perangkat. Menghapus data situs atau berpindah perangkat dapat menghilangkan riwayat. Versi ini menyimpan metadata dan pengaturan dasar project; file audio/gambar yang dipilih belum disimpan sebagai bagian riwayat.

## Build lokal
```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
trunk serve --port 8080
```
Buka `http://localhost:8080`.
