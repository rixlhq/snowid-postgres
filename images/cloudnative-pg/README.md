[![SnowID logo](https://raw.githubusercontent.com/rixlhq/snowid-postgres/main/assets/snowid-icon-light.svg)](https://github.com/rixlhq/snowid-postgres)

# `rixl/snowid-cloudnative-pg` — CloudNativePG with `pg_snowid`

[![Made by Rixl](https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjEgMSAzMCAzMCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000)](https://rixl.com)
[![Latest Release](https://img.shields.io/github/v/release/rixlhq/snowid-postgres?style=for-the-badge&labelColor=000000&color=18181b)](https://github.com/rixlhq/snowid-postgres/releases/latest)
[![PostgreSQL 18 and 19](https://img.shields.io/badge/PostgreSQL-18%20%7C%2019-18181b?style=for-the-badge&labelColor=000000)](https://www.postgresql.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-18181b?style=for-the-badge&labelColor=000000)](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE)

Official multi-architecture (`linux/amd64`, `linux/arm64`) [CloudNativePG](https://cloudnative-pg.io/) PostgreSQL images with the **[`pg_snowid`](https://github.com/rixlhq/snowid-postgres)** extension pre-installed for Kubernetes deployments.

Built and maintained by **[Rixl](https://rixl.com)** — the media infrastructure platform for video, image, and feed experiences.

> Looking for a standalone PostgreSQL Docker image? Use [`rixl/snowid-pg`](https://hub.docker.com/r/rixl/snowid-pg) instead.

## What Is Included

- Built directly on `ghcr.io/cloudnative-pg/postgresql:<version>-standard-trixie` (non-root `postgres` UID `26`)
- Compiled Rust (`pgrx`) **`pg_snowid`** extension for fast, lock-free 64-bit Snowflake (`bigint`) and 11-character URL-safe Base62 IDs
- Multi-arch manifests for `linux/amd64` and `linux/arm64`

## Supported Tags

Built on `ghcr.io/cloudnative-pg/postgresql:<version>-standard-trixie` (`linux/amd64`, `linux/arm64`):

| PostgreSQL | Rolling | Pinned Minor Tags |
| --- | --- | --- |
| **PG 19** | `19` | `19.0` |
| **PG 18** | `18` | `18.7`, `18.6`, `18.4`, `18.3`, `18.2`, `18.1` |

## CloudNativePG Cluster Example

`pg_snowid` uses PostgreSQL shared memory and must be added to `spec.postgresql.shared_preload_libraries`:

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
  bootstrap:
    initdb:
      database: app
      owner: app
      postInitApplicationSQL:
        - CREATE EXTENSION IF NOT EXISTS pg_snowid;
  storage:
    size: 20Gi
```

## Usage

Once the cluster is ready, generate time-sorted 64-bit `bigint` or 11-character Base62 IDs directly in PostgreSQL:

```sql
CREATE EXTENSION IF NOT EXISTS pg_snowid;

-- Optional for multi-primary / sharded clusters: assign unique node ID (0-1023, default 1)
SELECT snowid_set_node(1);

CREATE TABLE users (
    id bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE assets (
    id varchar(11) PRIMARY KEY DEFAULT snowid_generate_base62(2),
    storage_key text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);

-- Inspect active per-table generators and node ID
SELECT snowid_stats();
```

In a standard CloudNativePG primary/replica cluster, only the primary generates IDs. If you run multiple independent primary clusters or shards writing into a shared ID space, configure a distinct node ID (`0`–`1023`) on each cluster before generating IDs.

## Links & Documentation

- **Full SQL reference, architecture, and source:** [github.com/rixlhq/snowid-postgres](https://github.com/rixlhq/snowid-postgres)
- **Standalone PostgreSQL image:** [hub.docker.com/r/rixl/snowid-pg](https://hub.docker.com/r/rixl/snowid-pg)
- **PGXN package:** [pgxn.org/dist/pg_snowid](https://pgxn.org/dist/pg_snowid/)
- **Built by Rixl:** [rixl.com](https://rixl.com)
- **License:** MIT
