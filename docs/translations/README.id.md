<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-icon-dark.svg">
      <img alt="Logo SnowID" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID untuk PostgreSQL</h1>
  <p>Generator ID Snowflake yang berjalan di dalam PostgreSQL.<br>Primary key <code>bigint</code> yang terurut berdasarkan waktu, unik lintas node hingga 1.024 node.</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/rixlhq/snowid-postgres?style=for-the-badge&label=release&labelColor=000000&color=336791" height="28"></a>
<a href="https://hub.docker.com/r/rixl/snowid-pg"><img alt="Docker pulls" src="https://img.shields.io/docker/pulls/rixl/snowid-pg?style=for-the-badge&label=docker%20pulls&labelColor=000000&color=336791" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-336791?style=for-the-badge&labelColor=000000" height="28"></a>

<p>
  <a href="../../README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.pt-BR.md">Português</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.ko.md">한국어</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <b>Indonesia</b>
</p>

</div>

## Mulai cepat

Jalankan PostgreSQL 19 dengan ekstensi yang sudah dimuat:

```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

Lalu gunakan sebagai nilai default kolom:

```sql
CREATE EXTENSION pg_snowid;

CREATE TABLE users (
    id    bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);
```

Angka `1` adalah ID tabel. Beri setiap tabel nomornya sendiri, dan masing-masing akan mendapat generator yang terpisah.

Sudah menjalankan PostgreSQL 18 atau 19? Lihat [Instalasi](#instalasi).

## Isi sebuah ID

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-layout-dark.svg">
  <img alt="Nilai bigint 151819733950271234 terbagi menjadi timestamp 42-bit, ID node 10-bit, dan sequence 12-bit. Dalam Base62, ID yang sama adalah BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

Timestamp berada di depan, sehingga baris baru akan masuk di akhir indeks. Ini juga berarti waktu pembuatannya sudah ada di dalam key:

```sql
SELECT to_timestamp((snowid_get_timestamp(id) + 1704067200000) / 1000.0) FROM users;
```

Untuk URL dan API publik, `snowid_generate_base62()` mengembalikan jenis ID yang sama sebagai string pendek berisi huruf dan angka.

## Perbandingan dengan UUID dan sequence

| | Ukuran key | Indeks, 10 juta baris | Terurut waktu | Unik antar-node |
| --- | --- | --- | --- | --- |
| **SnowID** | 8 byte | 214 MB | Ya | Ya, hingga 1.024 |
| `bigserial` | 8 byte | 214 MB | Tidak | Tidak |
| UUIDv7 | 16 byte | 301 MB | Ya | Ya |
| UUIDv4 | 16 byte | 386 MB | Tidak | Ya |

<sub>Ukuran indeks primary key setelah 10 juta insert di PostgreSQL 19.0.</sub>

Pilih UUIDv7 jika Anda tidak bisa menetapkan ID node, atau jika klien membuat key sendiri. Jika Anda hanya punya satu database dan tidak membutuhkan timestamp di dalam key, `bigserial` lebih sederhana.

## Instalasi

| Metode | Cara mendapatkan |
| --- | --- |
| [Docker](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#docker) | `rixl/snowid-pg:19` |
| [CloudNativePG](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#cloudnativepg) | `rixl/snowid-cloudnative-pg:19` |
| [Binari Linux](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#linux-binaries) | [Rilis terbaru](https://github.com/rixlhq/snowid-postgres/releases/latest) |
| [PGXN](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#pgxn) | `pgxn install pg_snowid` |
| [Kode sumber](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#build-from-source) | `cargo pgrx install --release` |

PostgreSQL 18 dan 19 didukung, dengan image dan binari untuk `amd64` dan `arm64`. Kecuali jika Anda memakai image Docker, tambahkan ekstensi ini ke `postgresql.conf` lalu restart:

```ini
shared_preload_libraries = 'pg_snowid'
```

## Menjalankan lebih dari satu node

Setiap server dimulai sebagai node `1`. Jika beberapa server membuat ID untuk data yang sama, beri masing-masing ID node yang berbeda dalam rentang 0 sampai 1023:

```sql
SELECT snowid_set_node(5);
```

> [!IMPORTANT]
> Pengaturan ini disimpan di memori. Tetapkan lagi setiap kali setelah restart, sebelum ID pertama dibuat.

## Fungsi

| Fungsi | Mengembalikan |
| --- | --- |
| `snowid_generate(table_id)` | ID `bigint` baru |
| `snowid_generate_base62(table_id)` | ID baru sebagai teks Base62 |
| `snowid_generate_batch(table_id, count)` | Array berisi hingga 100.000 ID |
| `snowid_get_timestamp(id)` | Milidetik sejak 2024-01-01 UTC |
| `snowid_set_node(node)` | Tidak ada; menetapkan ID node server ini |

Setiap generator dapat menerbitkan 4.096 ID per milidetik. Jika melebihi itu, generator meminjam dari milidetik berikutnya, bukan menunggu. Jika timestamp sama sekali tidak boleh mendahului jam, gunakan varian `snowid_try_generate`.

[Referensi](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md) mencakup setiap fungsi, batasannya, dan cara kerja generator.

## Proyek terkait

SnowID dibuat oleh [Rixl](https://rixl.com), infrastruktur media untuk video, gambar, dan feed. Format ID yang sama tersedia untuk [Rust](https://github.com/rixlhq/snowid-rust) dan [Go](https://github.com/rixlhq/snowid-go).

Dirilis dengan [Lisensi MIT](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE).

Dokumen ini adalah terjemahan; versi yang paling mutakhir adalah [README bahasa Inggris](../../README.md).
