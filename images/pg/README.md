[![SnowID logo](https://raw.githubusercontent.com/rixlhq/snowid-postgres/main/assets/snowid-icon-light.svg)](https://github.com/rixlhq/snowid-postgres)

# `rixl/snowid-pg` — PostgreSQL with `pg_snowid`

[![Made by Rixl](https://img.shields.io/badge/MADE%20BY%20RIXL-000000.svg?style=for-the-badge&logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjQgNCAyNCAyNCIgZmlsbD0iI2ZmZmZmZiI%2BPHBhdGggZmlsbC1ydWxlPSJldmVub2RkIiBkPSJNNCA0aDE0YTggOCAwIDAgMSAzIDE1LjRsNyA4LjZoLTcuNUwxNCAyMGgtMnEtMiAwLTIgMnY2SDR2LTZhOCA4IDAgMCAxIDgtOGg2YTIgMiAwIDAgMCAwLTRINFoiLz48L3N2Zz4%3D&labelColor=000000)](https://rixl.com)
[![Latest Release](https://img.shields.io/github/v/release/rixlhq/snowid-postgres?style=for-the-badge&labelColor=000000&color=18181b)](https://github.com/rixlhq/snowid-postgres/releases/latest)
[![PostgreSQL 18 and 19](https://img.shields.io/badge/PostgreSQL-18%20%7C%2019-18181b?style=for-the-badge&labelColor=000000)](https://www.postgresql.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-18181b?style=for-the-badge&labelColor=000000)](https://github.com/rixlhq/snowid-postgres/blob/main/LICENSE)

Official multi-architecture (`linux/amd64`, `linux/arm64`) PostgreSQL Docker images with the **[`pg_snowid`](https://github.com/rixlhq/snowid-postgres)** extension pre-installed and `shared_preload_libraries = 'pg_snowid'` pre-configured.

Built and maintained by **[Rixl](https://rixl.com)** — the media infrastructure platform for video, image, and feed experiences.

> Running PostgreSQL on Kubernetes with CloudNativePG? Use [`rixl/snowid-cloudnative-pg`](https://hub.docker.com/r/rixl/snowid-cloudnative-pg) instead.

## What Is Included

- Official `postgres:<version>-trixie` base image
- Compiled Rust (`pgrx`) **`pg_snowid`** extension for fast, lock-free 64-bit Snowflake (`bigint`) and 11-character URL-safe Base62 IDs
- `shared_preload_libraries = 'pg_snowid'` enabled out of the box in `postgresql.conf.sample`
- Multi-arch manifests for `linux/amd64` and `linux/arm64`

## Supported Tags

Built on `postgres:<version>-trixie` (`linux/amd64`, `linux/arm64`):

| PostgreSQL | Rolling | Pinned Minor Tags |
| --- | --- | --- |
| **PG 19** | `19` | `19.0` |
| **PG 18** | `18` | `18.7`, `18.6`, `18.4`, `18.3`, `18.2`, `18.1` |

## Quick Start

### Docker Run

```bash
docker pull rixl/snowid-pg:19

docker run --name postgres-snowid \
  -e POSTGRES_USER=postgres \
  -e POSTGRES_PASSWORD=postgres \
  -e POSTGRES_DB=app \
  -p 5432:5432 \
  -d rixl/snowid-pg:19
```

### Docker Compose

```yaml
services:
  postgres:
    image: rixl/snowid-pg:19
    environment:
      POSTGRES_USER: postgres
      POSTGRES_PASSWORD: postgres
      POSTGRES_DB: app
    ports:
      - "5432:5432"
    volumes:
      - pgdata:/var/lib/postgresql
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U postgres"]
      interval: 5s
      timeout: 5s
      retries: 5

volumes:
  pgdata:
```

### Enable and Generate IDs

Connect with `psql` and enable the extension:

```sql
CREATE EXTENSION pg_snowid;

-- Optional for multi-node deployments: set unique node ID (0-1023, default 1) before generating IDs
SELECT snowid_set_node(1);

-- Numeric 64-bit Snowflake primary key
CREATE TABLE users (
    id bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now()
);

-- Compact 11-character URL-safe Base62 primary key
CREATE TABLE assets (
    id varchar(11) PRIMARY KEY DEFAULT snowid_generate_base62(2),
    storage_key text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now()
);

-- High-throughput batch reservation (up to 100,000 IDs per call)
SELECT unnest(snowid_generate_batch(1, 1000));
```

## Links & Documentation

- **Full SQL reference, architecture, and source:** [github.com/rixlhq/snowid-postgres](https://github.com/rixlhq/snowid-postgres)
- **CloudNativePG image:** [hub.docker.com/r/rixl/snowid-cloudnative-pg](https://hub.docker.com/r/rixl/snowid-cloudnative-pg)
- **PGXN package:** [pgxn.org/dist/pg_snowid](https://pgxn.org/dist/pg_snowid/)
- **Built by Rixl:** [rixl.com](https://rixl.com)
- **License:** MIT
