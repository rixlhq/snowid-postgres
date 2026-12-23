<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="assets/snowid-icon-dark.svg">
      <img alt="SnowID logo" src="assets/snowid-icon-light.svg" height="88">
    </picture>
  </a>
  <h1>SnowID for PostgreSQL</h1>
  <p>A Snowflake ID generator that runs inside PostgreSQL.<br>Time-sorted <code>bigint</code> primary keys, unique across up to 1,024 nodes.</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/rixlhq/snowid-postgres?style=for-the-badge&label=release&labelColor=000000&color=336791" height="28"></a>
<a href="https://hub.docker.com/r/rixl/snowid-pg"><img alt="Docker pulls" src="https://img.shields.io/docker/pulls/rixl/snowid-pg?style=for-the-badge&label=docker%20pulls&labelColor=000000&color=336791" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-336791?style=for-the-badge&labelColor=000000" height="28"></a>

<p>
  <b>English</b> ·
  <a href="docs/translations/README.zh-CN.md">简体中文</a> ·
  <a href="docs/translations/README.pt-BR.md">Português</a> ·
  <a href="docs/translations/README.es.md">Español</a> ·
  <a href="docs/translations/README.ja.md">日本語</a> ·
  <a href="docs/translations/README.ko.md">한국어</a> ·
  <a href="docs/translations/README.ru.md">Русский</a> ·
  <a href="docs/translations/README.tr.md">Türkçe</a> ·
  <a href="docs/translations/README.fr.md">Français</a> ·
  <a href="docs/translations/README.de.md">Deutsch</a> ·
  <a href="docs/translations/README.id.md">Indonesia</a>
</p>

</div>

## Quick start

Start PostgreSQL 19 with the extension already loaded:

```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

Then use it as a column default:

```sql
CREATE EXTENSION pg_snowid;

CREATE TABLE users (
    id    bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);
```

The `1` is a table ID. Give each table its own number, and each gets an independent generator.

Already running PostgreSQL 18 or 19? See [Installation](#installation).

## What's in an ID

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/snowid-layout-dark.svg">
  <img alt="The bigint 151819733950271234 splits into a 42-bit timestamp, a 10-bit node ID and a 12-bit sequence. In Base62 the same ID is BDKpYLONVK." src="assets/snowid-layout-light.svg" width="720">
</picture>

The timestamp comes first, so new rows land at the end of the index. It also means the creation time is already in the key:

```sql
SELECT to_timestamp((snowid_get_timestamp(id) + 1704067200000) / 1000.0) FROM users;
```

For URLs and public APIs, `snowid_generate_base62()` returns the same kind of ID as a short string of letters and digits.

## Compared with UUIDs and sequences

| | Key size | Index, 10M rows | Time-sorted | Unique across nodes |
| --- | --- | --- | --- | --- |
| **SnowID** | 8 bytes | 214 MB | Yes | Yes, up to 1,024 |
| `bigserial` | 8 bytes | 214 MB | No | No |
| UUIDv7 | 16 bytes | 301 MB | Yes | Yes |
| UUIDv4 | 16 bytes | 386 MB | No | Yes |

<sub>Size of the primary key index after 10 million inserts on PostgreSQL 19.0.</sub>

Choose UUIDv7 if you can't assign node IDs, or if clients generate their own keys. If you have a single database and don't need timestamps in your keys, `bigserial` is simpler.

## Installation

| Method | Get it |
| --- | --- |
| [Docker](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#docker) | `rixl/snowid-pg:19` |
| [CloudNativePG](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#cloudnativepg) | `rixl/snowid-cloudnative-pg:19` |
| [Linux binaries](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#linux-binaries) | [Latest release](https://github.com/rixlhq/snowid-postgres/releases/latest) |
| [PGXN](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#pgxn) | `pgxn install pg_snowid` |
| [Source](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md#build-from-source) | `cargo pgrx install --release` |

PostgreSQL 18 and 19 are supported, with images and binaries for `amd64` and `arm64`. Unless you use the Docker image, add the extension to `postgresql.conf` and restart:

```ini
shared_preload_libraries = 'pg_snowid'
```

## Running more than one node

Every server starts as node `1`. If several servers generate IDs for the same data, give each one a different node ID from 0 to 1023:

```sql
SELECT snowid_set_node(5);
```

> [!IMPORTANT]
> The setting is held in memory. Set it again after every restart, before the first ID is generated.

## Functions

| Function | Returns |
| --- | --- |
| `snowid_generate(table_id)` | A new `bigint` ID |
| `snowid_generate_base62(table_id)` | A new ID as Base62 text |
| `snowid_generate_batch(table_id, count)` | An array of up to 100,000 IDs |
| `snowid_get_timestamp(id)` | Milliseconds since 2024-01-01 UTC |
| `snowid_set_node(node)` | Nothing; sets this server's node ID |

Each generator can issue 4,096 IDs per millisecond. Past that it borrows from the next millisecond instead of waiting. If timestamps must never run ahead of the clock, use the `snowid_try_generate` variants.

The [reference](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md) covers every function, limits and how the generators work.

## Related projects

SnowID is built by [Rixl](https://rixl.com), media infrastructure for video, images and feeds. The same ID format is available for [Rust](https://github.com/rixlhq/snowid-rust) and [Go](https://github.com/rixlhq/snowid-go).

Released under the [MIT License](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE).
