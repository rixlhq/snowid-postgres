<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-icon-dark.svg">
      <img alt="SnowID logosu" src="../../assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>PostgreSQL için SnowID</h1>
  <p>PostgreSQL içinde çalışan bir Snowflake ID üreteci.<br>Zamana göre sıralı <code>bigint</code> birincil anahtarlar, 1.024 node'a kadar benzersiz.</p>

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
  <b>Türkçe</b> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.id.md">Indonesia</a>
</p>

</div>

## Hızlı başlangıç

PostgreSQL 19'u uzantı yüklü halde başlatın:

```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

Ardından sütunun varsayılan değeri olarak kullanın:

```sql
CREATE EXTENSION pg_snowid;

CREATE TABLE users (
    id    bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);
```

Buradaki `1`, tablo ID'sidir. Her tabloya kendi numarasını verin; böylece her biri bağımsız bir üretece sahip olur.

PostgreSQL 18 veya 19'u zaten kullanıyor musunuz? [Kurulum](#kurulum) bölümüne bakın.

## Bir ID'nin içinde ne var

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../assets/snowid-layout-dark.svg">
  <img alt="151819733950271234 değerindeki bigint; 42 bitlik zaman damgası, 10 bitlik node ID'si ve 12 bitlik sıra numarasına ayrılır. Aynı ID'nin Base62 karşılığı BDKpYLONVK." src="../../assets/snowid-layout-light.svg" width="720">
</picture>

Zaman damgası en başta gelir, böylece yeni satırlar indeksin sonuna eklenir. Ayrıca oluşturulma zamanı da zaten anahtarın içindedir:

```sql
SELECT to_timestamp((snowid_get_timestamp(id) + 1704067200000) / 1000.0) FROM users;
```

URL'ler ve herkese açık API'ler için `snowid_generate_base62()` aynı türden bir ID'yi harf ve rakamlardan oluşan kısa bir dize olarak döndürür.

## UUID'ler ve sequence'lerle karşılaştırma

| | Anahtar boyutu | İndeks, 10 milyon satır | Zamana göre sıralı | Node'lar arasında benzersiz |
| --- | --- | --- | --- | --- |
| **SnowID** | 8 bayt | 214 MB | Evet | Evet, 1.024'e kadar |
| `bigserial` | 8 bayt | 214 MB | Hayır | Hayır |
| UUIDv7 | 16 bayt | 301 MB | Evet | Evet |
| UUIDv4 | 16 bayt | 386 MB | Hayır | Evet |

<sub>PostgreSQL 19.0'da 10 milyon satır eklendikten sonra birincil anahtar indeksinin boyutu.</sub>

Node ID'leri atayamıyorsanız veya istemciler anahtarlarını kendileri üretiyorsa UUIDv7'yi seçin. Tek bir veritabanınız varsa ve anahtarlarınızda zaman damgasına ihtiyacınız yoksa `bigserial` daha basittir.

## Kurulum

| Yöntem | Nasıl alınır |
| --- | --- |
| [Docker](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#docker) | `rixl/snowid-pg:19` |
| [CloudNativePG](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#cloudnativepg) | `rixl/snowid-cloudnative-pg:19` |
| [Linux ikili dosyaları](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#linux-binaries) | [Son sürüm](https://github.com/rixlhq/snowid-postgres/releases/latest) |
| [PGXN](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#pgxn) | `pgxn install pg_snowid` |
| [Kaynak kod](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#build-from-source) | `cargo pgrx install --release` |

PostgreSQL 18 ve 19 desteklenir; `amd64` ve `arm64` için imajlar ve ikili dosyalar bulunur. Docker imajını kullanmıyorsanız uzantıyı `postgresql.conf` dosyasına ekleyin ve yeniden başlatın:

```ini
shared_preload_libraries = 'pg_snowid'
```

## Birden fazla node çalıştırma

Her sunucu `1` numaralı node olarak başlar. Birden fazla sunucu aynı veriler için ID üretiyorsa, her birine 0 ile 1023 arasında farklı bir node ID'si verin:

```sql
SELECT snowid_set_node(5);
```

> [!IMPORTANT]
> Bu ayar bellekte tutulur. Her yeniden başlatmadan sonra, ilk ID üretilmeden önce tekrar ayarlayın.

## Fonksiyonlar

| Fonksiyon | Dönen değer |
| --- | --- |
| `snowid_generate(table_id)` | Yeni bir `bigint` ID |
| `snowid_generate_base62(table_id)` | Base62 metni olarak yeni bir ID |
| `snowid_generate_batch(table_id, count)` | 100.000'e kadar ID içeren bir dizi |
| `snowid_get_timestamp(id)` | 2024-01-01 UTC'den bu yana geçen milisaniye sayısı |
| `snowid_set_node(node)` | Değer döndürmez; bu sunucunun node ID'sini ayarlar |

Her üreteç milisaniyede 4.096 ID üretebilir. Bu sayı aşıldığında beklemek yerine sonraki milisaniyeden ödünç alır. Zaman damgalarının asla saatin önüne geçmemesi gerekiyorsa `snowid_try_generate` varyantlarını kullanın.

[Referans](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md) tüm fonksiyonları, sınırları ve üreteçlerin nasıl çalıştığını anlatır.

## İlgili projeler

SnowID; video, görsel ve içerik akışları için medya altyapısı sağlayan [Rixl](https://rixl.com) tarafından geliştirilmiştir. Aynı ID biçimi [Rust](https://github.com/rixlhq/snowid-rust) ve [Go](https://github.com/rixlhq/snowid-go) için de mevcuttur.

[MIT Lisansı](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE) altında yayımlanmıştır.

Bu belge bir çeviridir; en güncel sürüm [İngilizce README](../../README.md) dosyasıdır.
