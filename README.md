<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-postgres/main/assets/snowid-icon-dark.svg">
      <img alt="SnowID logo" src="https://raw.githubusercontent.com/rixlhq/snowid-postgres/main/assets/snowid-icon-light.svg" height="128">
    </picture>
  </a>
  <h1>SnowID for PostgreSQL</h1>
  <p>Fast, lock-free 64-bit Snowflake and Base62 ID generator extension for PostgreSQL 18 and 19.</p>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/releases/latest"><img alt="Latest Release" src="https://img.shields.io/github/v/release/rixlhq/snowid-postgres?style=for-the-badge&labelColor=000000&color=18181b" height="28"></a>
<a href="https://pgxn.org/dist/pg_snowid/"><img alt="PGXN" src="https://img.shields.io/badge/PGXN-pg__snowid-18181b?style=for-the-badge&labelColor=000000" height="28"></a>
<a href="https://hub.docker.com/r/rixl/snowid-pg"><img alt="Docker Hub" src="https://img.shields.io/docker/pulls/rixl/snowid-pg?style=for-the-badge&label=Docker%20Hub&labelColor=000000&color=18181b" height="28"></a>
<a href="https://www.postgresql.org/"><img alt="PostgreSQL 18 and 19" src="https://img.shields.io/badge/PostgreSQL-18%20%7C%2019-18181b?style=for-the-badge&labelColor=000000" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/License-MIT-18181b?style=for-the-badge&labelColor=000000" height="28"></a>

</div>

**`pg_snowid`** is an open-source PostgreSQL extension written in Rust ([pgrx](https://github.com/pgcentralfoundation/pgrx)) for generating distributed, time-sorted, monotonic **64-bit Snowflake `bigint` primary keys** and compact **11-character URL-safe Base62 IDs** natively inside PostgreSQL 18 and 19.

Built and maintained in production by **[Rixl](https://rixl.com)** — the media infrastructure platform for video, image, and feed experiences — and powered by the [snowid](https://crates.io/crates/snowid) Rust library.

---

## Quick Start

Run PostgreSQL 19 with `pg_snowid` preloaded:

```bash
docker run -d -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

Enable the extension and attach it as a primary key default (assign a unique positive `table_id` per table):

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

Generate batches for bulk inserts or decode an ID's creation timestamp directly to `timestamptz`:

```sql
SELECT unnest(snowid_generate_batch(1, 1000));
SELECT to_timestamp((snowid_get_timestamp(151819733950271234) + 1704067200000) / 1000.0);
```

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

Full setup for Kubernetes / CloudNativePG, verified tarball installs, source builds, and upgrades: **[Installation Guide](https://github.com/rixlhq/snowid-postgres/blob/main/docs/installation.md)**.

---

## Why `pg_snowid`?

Compared to PostgreSQL `BIGSERIAL`, `UUIDv4`, and `UUIDv7`, `pg_snowid` delivers distributed multi-node uniqueness with half the storage and B-tree index footprint of 16-byte UUIDs:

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

- **Better B-tree locality:** 8-byte monotonic `bigint` keys append sequentially, avoiding `UUIDv4` page splits and cutting index size vs `UUIDv7`.
- **Lock-free shared memory:** Up to `1,024` per-table generators live in shared memory via Fibonacci hashing — concurrent inserts into different tables never contend.
- **Non-blocking under burst load:** Advances logical timestamps when a table exceeds `4,096` IDs/ms, with `snowid_try_generate*` available for strict wall-clock mode.
- **Compact URL-safe Base62:** Encodes any 64-bit Snowflake ID into 11 alphanumeric characters (`0-9`, `a-z`, `A-Z`) for public APIs and short links.
- **Long horizon:** 42-bit millisecond timestamp covers ~139 years from `2024-01-01T00:00:00Z` across `1,024` nodes (`0`–`1023`).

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

Detailed multi-node configuration, batching, wall-clock semantics, and shared-memory internals: **[Usage & Architecture Reference](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md)**.

---

## FAQ

**How do I configure `pg_snowid` for multi-node or sharded PostgreSQL?**
Call `SELECT snowid_set_node(<0..1023>);` on each PostgreSQL instance before generating IDs (default is `1` and freezes after first generator creation until restart).

**Can I use `pg_snowid` with CloudNativePG on Kubernetes?**
Yes — use `rixl/snowid-cloudnative-pg:19` (or `:18`) and add `pg_snowid` to `spec.postgresql.shared_preload_libraries`.

**What happens under bursts above 4,096 IDs/ms per table?**
`snowid_generate*` advances its logical timestamp immediately without sleeping so IDs stay strictly monotonic. Use `snowid_try_generate*` if you need strict wall-clock-only timestamps.

---

## Ecosystem & License

- **[Rixl](https://rixl.com)** — Media infrastructure for video, image, and feed experiences
- **[snowid (Rust)](https://github.com/rixlhq/snowid-rust)** · **[snowid-go](https://github.com/rixlhq/snowid-go)** · **[pgrx](https://github.com/pgcentralfoundation/pgrx)**
- Licensed under the [MIT License](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE)
