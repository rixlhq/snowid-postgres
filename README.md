<div align="center">
  <a href="https://github.com/rixlhq/snowid-postgres">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/rixlhq/snowid-postgres/main/assets/snowid-icon-dark.svg">
      <img alt="SnowID logo" src="https://raw.githubusercontent.com/rixlhq/snowid-postgres/main/assets/snowid-icon-light.svg" height="128">
    </picture>
  </a>
  <h1>SnowID for PostgreSQL</h1>

<a href="https://rixl.com"><img alt="Made by Rixl" src="https://raw.githubusercontent.com/rixlhq/snowid-postgres/main/assets/made-by-rixl.svg" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/releases/latest"><img alt="Latest Release" src="https://img.shields.io/github/v/release/rixlhq/snowid-postgres?style=for-the-badge&labelColor=000000&color=18181b" height="28"></a>
<a href="https://pgxn.org/dist/pg_snowid/"><img alt="PGXN" src="https://img.shields.io/badge/PGXN-pg__snowid-18181b?style=for-the-badge&labelColor=000000" height="28"></a>
<a href="https://hub.docker.com/r/rixl/snowid-pg"><img alt="Docker Hub" src="https://img.shields.io/docker/pulls/rixl/snowid-pg?style=for-the-badge&label=Docker%20Hub&labelColor=000000&color=18181b" height="28"></a>
<a href="https://www.postgresql.org/"><img alt="PostgreSQL 18 and 19" src="https://img.shields.io/badge/PostgreSQL-18%20%7C%2019-18181b?style=for-the-badge&labelColor=000000" height="28"></a>
<a href="https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/License-MIT-18181b?style=for-the-badge&labelColor=000000" height="28"></a>

</div>

**`pg_snowid`** is a high-performance, lock-free PostgreSQL extension written in Rust ([pgrx](https://github.com/pgcentralfoundation/pgrx)) that generates time-sorted, monotonic **64-bit Snowflake-like `bigint` IDs** and compact **11-character Base62 IDs** natively inside PostgreSQL 18 and 19.

Built and maintained by **[Rixl](https://rixl.com)** — the media infrastructure platform for video, image, and feed experiences — and powered by the open-source [snowid](https://crates.io/crates/snowid) Rust library.

## Why pg_snowid?

Choosing a primary key strategy in PostgreSQL directly impacts index bloat, write throughput, and multi-node scalability. `pg_snowid` combines the compact 8-byte footprint of `bigint` with the distributed uniqueness and time-ordering of Snowflake IDs:

| Strategy | Size | Time-Sorted | Multi-Node Safe | URL-Friendly Encoding | Index Locality |
| --- | --- | --- | --- | --- | --- |
| **`pg_snowid` (`bigint`)** | 8 bytes | Yes | Yes (up to 1,024 nodes) | Built-in Base62 (`varchar(11)`) | High (monotonic append) |
| `BIGSERIAL` / `IDENTITY` | 8 bytes | Sequence only | No (single sequence) | No | High |
| `UUIDv4` (`gen_random_uuid()`) | 16 bytes | No | Yes | 36-char string | Poor (random B-tree splits) |
| `UUIDv7` (`uuidv7()`) | 16 bytes | Yes | Yes | 36-char string | High (2x key size vs `bigint`) |

Key engineering properties:

- **Lock-free shared memory:** Per-table generators live in a fixed shared-memory table indexed by Fibonacci hashing. Backends using different `table_id`s never contend; backends sharing a `table_id` reserve IDs atomically.
- **Non-blocking under burst load:** Uses SnowID 3.1 logical timestamp generation by default, advancing the logical timestamp instead of sleeping when a millisecond's 4,096-ID sequence fills up.
- **Strict wall-clock option:** `snowid_try_generate*` functions return `NULL` (or a partial batch) instead of advancing past wall-clock time.
- **Batch reservation:** Generate up to `100,000` IDs in a single call for bulk `COPY` / `INSERT` pipelines.
- **Production distribution:** Published as multi-arch Docker images (`amd64`/`arm64`) for standard PostgreSQL and [CloudNativePG](https://cloudnative-pg.io/), prebuilt Linux tarballs on GitHub Releases, and source packages on [PGXN](https://pgxn.org/dist/pg_snowid/).

## ID Bit Layout & Base62 Format

Every numeric SnowID fits cleanly into a signed PostgreSQL `bigint` (`int8`):

```text
+------------------------------------------+------------+------------+
|           TIMESTAMP (42 bits)            | NODE (10)  |  SEQ (12)  |
+------------------------------------------+------------+------------+
Example numeric ID: 151819733950271234
Example Base62 ID:  "2qPfVQh7Jw9"
```

- **Timestamp (42 bits):** Milliseconds since the SnowID custom epoch `2024-01-01T00:00:00Z` (`1704067200000` Unix ms) — ~139 years of range.
- **Node ID (10 bits):** Up to `1,024` distinct PostgreSQL instances (`0`–`1023`).
- **Sequence (12 bits):** `4,096` unique IDs per millisecond per node per `table_id` before logical timestamp advancement.
- **Base62 representation:** Uses `0-9`, `a-z`, `A-Z` with a maximum length of 11 characters for any 64-bit ID — compact, URL-safe, and free of special characters.

## Installation

`pg_snowid` uses PostgreSQL shared memory and **must be loaded via `shared_preload_libraries`**.

### Docker (Standard PostgreSQL)

Prebuilt multi-arch (`linux/amd64`, `linux/arm64`) images based on official `postgres:<version>-trixie` are published to [Docker Hub (`rixl/snowid-pg`)](https://hub.docker.com/r/rixl/snowid-pg) for PostgreSQL 18 and 19 with `pg_snowid` installed and `shared_preload_libraries = 'pg_snowid'` already configured:

```bash
docker pull rixl/snowid-pg:19
docker run --name postgres-snowid -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

Tags are available for major channels (`19`, `18`) and pinned minor versions (`19.0`, `18.7`, `18.6`, `18.4`, `18.3`, `18.2`, `18.1`).

### Kubernetes / CloudNativePG

Multi-arch images built on `ghcr.io/cloudnative-pg/postgresql` are published to [Docker Hub (`rixl/snowid-cloudnative-pg`)](https://hub.docker.com/r/rixl/snowid-cloudnative-pg):

```yaml
apiVersion: postgresql.cnpg.io/v1
kind: Cluster
metadata:
  name: app-db
spec:
  instances: 3
  imageName: rixl/snowid-cloudnative-pg:19
  postgresql:
    shared_preload_libraries:
      - pg_snowid
  storage:
    size: 20Gi
```

### Prebuilt Linux Binaries (GitHub Releases)

Every tagged release on [GitHub Releases](https://github.com/rixlhq/snowid-postgres/releases/latest) includes prebuilt tarballs for PostgreSQL 18 and 19 on `linux/amd64` and `linux/arm64`, along with `SHA256SUMS.txt`:

```bash
VERSION=$(curl -fsSL https://api.github.com/repos/rixlhq/snowid-postgres/releases/latest | sed -nE 's/.*"tag_name": *"([^"]+)".*/\1/p')
PG_MAJOR=19
ARCH=amd64

curl -fsSLO "https://github.com/rixlhq/snowid-postgres/releases/download/${VERSION}/pg_snowid-${VERSION}-pg${PG_MAJOR}-linux-${ARCH}.tar.gz"
curl -fsSLO "https://github.com/rixlhq/snowid-postgres/releases/download/${VERSION}/SHA256SUMS.txt"
grep "pg_snowid-${VERSION}-pg${PG_MAJOR}-linux-${ARCH}.tar.gz" SHA256SUMS.txt | sha256sum -c -
sudo tar -xzf "pg_snowid-${VERSION}-pg${PG_MAJOR}-linux-${ARCH}.tar.gz" -C /
```

Then enable `shared_preload_libraries = 'pg_snowid'` in `postgresql.conf` and restart PostgreSQL.

### PGXN

Install from source via the [PostgreSQL Extension Network (PGXN)](https://pgxn.org/dist/pg_snowid/) (requires a Rust toolchain and matching `cargo-pgrx` version):

```bash
pgxn install pg_snowid
```

### Build from Source

Requires Rust (see `rust-version` in `Cargo.toml`) and `cargo-pgrx` matching the `pgrx` version in `Cargo.toml`:

```bash
git clone https://github.com/rixlhq/snowid-postgres.git
cd snowid-postgres
cargo pgrx install --release
```

Add `pg_snowid` to `postgresql.conf` and restart PostgreSQL:

```ini
shared_preload_libraries = 'pg_snowid'
```

## Quick Start

Enable the extension in your database:

```sql
CREATE EXTENSION pg_snowid;
```

### Configure a Node ID (Multi-Node Deployments)

If `snowid_set_node` is not called, `pg_snowid` uses the fixed default node ID `1` (it is never auto-derived from hostname or IP). In multi-node or sharded deployments, assign a distinct node ID (`0`–`1023`) on each PostgreSQL instance before generating IDs:

```sql
SELECT snowid_set_node(5);
SELECT snowid_get_node();
```

Once the first generator is initialized on an instance, the node ID is frozen until PostgreSQL restarts (calling `snowid_set_node` with a different value after that raises an error; calling it with the current value is a no-op).

### Use as Table Primary Keys

Pass a unique positive integer `table_id` (`1` to `2147483647`) per table so each table receives its own independent shared-memory generator:

```sql
CREATE TABLE users (
    id bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE posts (
    id bigint PRIMARY KEY DEFAULT snowid_generate(2),
    user_id bigint NOT NULL REFERENCES users(id),
    title text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE media_assets (
    id varchar(11) PRIMARY KEY DEFAULT snowid_generate_base62(3),
    storage_key text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);
```

Up to `1,024` distinct `table_id` generators are supported per PostgreSQL server. If your workload needs more, open an issue on [GitHub](https://github.com/rixlhq/snowid-postgres/issues).

### Batch Generation for Bulk Inserts

Reserve up to `100,000` monotonic IDs in one call for high-throughput batch writes:

```sql
SELECT unnest(snowid_generate_batch(1, 1000));

-- Wall-clock only: returns only IDs immediately available without advancing logical time
SELECT unnest(snowid_try_generate_batch(1, 1000));
```

### Strict Wall-Clock Generation

By default, `snowid_generate` and `snowid_generate_base62` advance the logical timestamp component when a millisecond's 4,096 sequence slots fill up, eliminating hot-path waits under burst load.

If your application requires strict wall-clock timestamps (never running ahead of system time), use the `try_*` functions. They return `NULL` when the current wall-clock millisecond is exhausted or the generator is ahead of wall-clock time:

```sql
SELECT snowid_try_generate(1);
SELECT snowid_try_generate_base62(1);
```

### Extract Timestamps & Inspect Runtime Stats

`snowid_get_timestamp` and `snowid_get_timestamp_base62` return milliseconds since the SnowID epoch (`2024-01-01T00:00:00Z`). Add `1704067200000` to convert to Unix milliseconds or PostgreSQL `timestamptz`:

```sql
-- Milliseconds since 2024-01-01 UTC
SELECT snowid_get_timestamp(151819733950271234);
SELECT snowid_get_timestamp_base62('2qPfVQh7Jw9');

-- Convert directly to PostgreSQL timestamptz
SELECT to_timestamp((snowid_get_timestamp(151819733950271234) + 1704067200000) / 1000.0);

-- Inspect active generators, node ID, and capacity
SELECT snowid_stats();
```

## SQL Function Reference

| Function | Return Type | Notes |
| --- | --- | --- |
| `snowid_set_node(node smallint)` | `void` | Sets instance node ID (`0`–`1023`). Must be called before first generator creation. |
| `snowid_get_node()` | `smallint` | Returns the current node ID (default `1`). |
| `snowid_generate(table_id oid)` | `bigint` | Generates one 64-bit SnowID using logical timestamp generation. |
| `snowid_generate_base62(table_id oid)` | `text` | Generates one Base62-encoded SnowID (up to 11 chars) using logical timestamp generation. |
| `snowid_try_generate(table_id oid)` | `bigint` | Generates one SnowID from current wall-clock ms, or returns `NULL`. |
| `snowid_try_generate_base62(table_id oid)` | `text` | Generates one Base62 SnowID from current wall-clock ms, or returns `NULL`. |
| `snowid_generate_batch(table_id oid, count int)` | `bigint[]` | Reserves `count` (`0`–`100000`) monotonic IDs using logical batch reservation. |
| `snowid_try_generate_batch(table_id oid, count int)` | `bigint[]` | Reserves up to `count` (`0`–`100000`) IDs available immediately without logical advancement. |
| `snowid_get_timestamp(id bigint)` | `bigint` | Extracts milliseconds since `2024-01-01T00:00:00Z` from a non-negative SnowID. |
| `snowid_get_timestamp_base62(encoded_id text)` | `bigint` | Extracts milliseconds since `2024-01-01T00:00:00Z` from a Base62 SnowID. |
| `snowid_stats()` | `text` | Returns total active generators, registered `table_id`s, node ID, and max table capacity. |

## Architecture & Concurrency

- **Shared-memory generator table:** At PostgreSQL startup (`_PG_init`), `pg_snowid` reserves a fixed ~132 KiB shared-memory segment holding up to `1,024` per-table `SnowID` generators.
- **Lock-free lookups & lazy creation:** Slots are probed with Fibonacci hashing (`table_id * 0x9E3779B9`). First-use initialization claims a slot via atomic compare-and-swap and publishes it with release/acquire memory ordering; subsequent lookups take zero locks.
- **Contention isolation:** Each `table_id` owns its own atomic generator state, so concurrent inserts into different tables never contend. Keep `table_id` distinct per table (or shard) for maximum throughput.

## Upgrading

After installing a newer version of the extension library and restarting PostgreSQL if required, run:

```sql
ALTER EXTENSION pg_snowid UPDATE;
```

## Development

```bash
cargo pgrx test pg18
cargo pgrx test pg19
cargo pgrx package
```

## Ecosystem & Credits

- **[Rixl](https://rixl.com)** — Media infrastructure for video, image, and feed experiences, where `pg_snowid` is built and maintained.
- **[snowid (Rust)](https://github.com/rixlhq/snowid-rust)** — Core Rust Snowflake & Base62 ID library ([crates.io](https://crates.io/crates/snowid)).
- **[snowid-go](https://github.com/rixlhq/snowid-go)** — Go implementation of the SnowID format.
- **[pgrx](https://github.com/pgcentralfoundation/pgrx)** — Rust framework for building PostgreSQL extensions.

## License

Licensed under the [MIT License](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE).
