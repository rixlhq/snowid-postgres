<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-postgres/main/assets/snowid-icon-dark.svg">
      <img alt="SnowID logo" src="https://raw.githubusercontent.com/rixlhq/snowid-postgres/main/assets/snowid-icon-light.svg" height="128">
    </picture>
  </a>
  <h1>SnowID for PostgreSQL</h1>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/releases/latest"><img alt="Latest Release" src="https://img.shields.io/github/v/release/rixlhq/snowid-postgres?style=for-the-badge&labelColor=000000&color=18181b" height="28"></a>
<a href="https://pgxn.org/dist/pg_snowid/"><img alt="PGXN" src="https://img.shields.io/badge/PGXN-pg__snowid-18181b?style=for-the-badge&labelColor=000000" height="28"></a>
<a href="https://hub.docker.com/r/rixl/snowid-pg"><img alt="Docker Hub" src="https://img.shields.io/docker/pulls/rixl/snowid-pg?style=for-the-badge&label=Docker%20Hub&labelColor=000000&color=18181b" height="28"></a>
<a href="https://www.postgresql.org/"><img alt="PostgreSQL 18 and 19" src="https://img.shields.io/badge/PostgreSQL-18%20%7C%2019-18181b?style=for-the-badge&labelColor=000000" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/License-MIT-18181b?style=for-the-badge&labelColor=000000" height="28"></a>

</div>

Lock-free 64-bit Snowflake (`bigint`) and 11-char Base62 ID generator extension for PostgreSQL 18 and 19, written in Rust ([pgrx](https://github.com/pgcentralfoundation/pgrx)). Built by **[Rixl](https://rixl.com)** on top of [snowid](https://crates.io/crates/snowid).

---

## Quick Start

Start PostgreSQL 19 with `pg_snowid` preloaded:

```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

Enable the extension and use it as a primary key default (each table gets a unique positive `table_id`):

```sql
CREATE EXTENSION pg_snowid;

CREATE TABLE users (
    id bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);

CREATE TABLE assets (
    id varchar(11) PRIMARY KEY DEFAULT snowid_generate_base62(2),
    storage_key text NOT NULL
);
```

In multi-node deployments, call `SELECT snowid_set_node(5);` (`0`–`1023`, default `1`) on each instance before generating IDs.

---

## Installation

`pg_snowid` uses PostgreSQL shared memory and requires `shared_preload_libraries = 'pg_snowid'`.

| Channel | Command / Image | Platforms |
| --- | --- | --- |
| **Docker** | `docker pull rixl/snowid-pg:19` | PG 18–19 · `amd64`, `arm64` |
| **CloudNativePG** | `rixl/snowid-cloudnative-pg:19` | PG 18–19 · `amd64`, `arm64` |
| **GitHub Releases** | `.tar.gz` + `SHA256SUMS.txt` | PG 18–19 · `amd64`, `arm64` |
| **PGXN** | `pgxn install pg_snowid` | Source (Rust + `cargo-pgrx`) |
| **Source** | `cargo pgrx install --release` | Source (Rust + `cargo-pgrx`) |

See the **[Installation Guide](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md)** for CloudNativePG YAML, verified tarball downloads, source builds, and upgrades.

---

## Why `pg_snowid`?

| Type | Size | Time-Sorted | Multi-Node | URL-Safe |
| --- | --- | --- | --- | --- |
| **`pg_snowid`** | 8 B | Yes | Yes (1,024) | Base62 (11 chars) |
| `BIGSERIAL` | 8 B | No | No | No |
| `UUIDv4` | 16 B | No | Yes | 36 chars |
| `UUIDv7` | 16 B | Yes | Yes | 36 chars |

```text
+------------------------------------------+------------+------------+
|           TIMESTAMP (42 bits)            | NODE (10)  |  SEQ (12)  |
+------------------------------------------+------------+------------+
Numeric: 151819733950271234   |   Base62: "2qPfVQh7Jw9"
```

- **42-bit timestamp** (~139 years from `2024-01-01T00:00:00Z`), **10-bit node** (`0`–`1023`), **12-bit sequence** (`4,096` IDs/ms/table).
- **Lock-free shared memory** with per-table generators (up to `1,024` tables) and non-blocking logical timestamp advancement under burst load.

---

## SQL Functions

| Function | Returns | Description |
| --- | --- | --- |
| `snowid_generate(table_id)` | `bigint` | Generate 64-bit SnowID |
| `snowid_generate_base62(table_id)` | `text` | Generate 11-char Base62 ID |
| `snowid_generate_batch(table_id, n)` | `bigint[]` | Reserve up to `100,000` IDs |
| `snowid_try_generate(table_id)` | `bigint` | Wall-clock only, or `NULL` |
| `snowid_try_generate_base62(table_id)` | `text` | Wall-clock Base62, or `NULL` |
| `snowid_try_generate_batch(table_id, n)` | `bigint[]` | Wall-clock batch reservation |
| `snowid_set_node(node)` | `void` | Set node ID (`0`–`1023`) |
| `snowid_get_node()` | `smallint` | Current node ID (default `1`) |
| `snowid_get_timestamp(id)` | `bigint` | Milliseconds since epoch |
| `snowid_get_timestamp_base62(id)` | `bigint` | Milliseconds from Base62 ID |
| `snowid_stats()` | `text` | Active generators and node ID |

See the **[Usage & Architecture Reference](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md)** for multi-node setup, batch inserts, strict wall-clock mode, `timestamptz` conversion, and shared-memory internals.

---

## Ecosystem & License

- **[Rixl](https://rixl.com)** — Media infrastructure for video, image, and feed experiences
- **[snowid (Rust)](https://github.com/rixlhq/snowid-rust)** · **[snowid-go](https://github.com/rixlhq/snowid-go)** · **[pgrx](https://github.com/pgcentralfoundation/pgrx)**
- Licensed under [MIT](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE)
