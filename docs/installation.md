# Installation Guide

`pg_snowid` allocates a fixed shared-memory table at startup and **must be loaded via `shared_preload_libraries`**.

## Docker (Standard PostgreSQL)

Prebuilt multi-arch (`linux/amd64`, `linux/arm64`) images based on official `postgres:<version>-trixie` are published to [Docker Hub (`rixl/snowid-pg`)](https://hub.docker.com/r/rixl/snowid-pg) with `pg_snowid` installed and `shared_preload_libraries = 'pg_snowid'` preconfigured:

```bash
docker pull rixl/snowid-pg:19
docker run --name postgres-snowid -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

Available tags cover PostgreSQL 19 (`19`, `19.0`) and PostgreSQL 18 (`18`, `18.7`, `18.6`, `18.4`, `18.3`, `18.2`, `18.1`).

## Kubernetes / CloudNativePG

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
  bootstrap:
    initdb:
      database: app
      owner: app
      postInitApplicationSQL:
        - CREATE EXTENSION IF NOT EXISTS pg_snowid;
  storage:
    size: 20Gi
```

## Prebuilt Linux Binaries (GitHub Releases)

Every tagged release on [GitHub Releases](https://github.com/rixlhq/snowid-postgres/releases/latest) includes prebuilt tarballs for PostgreSQL 18 and 19 on `linux/amd64` and `linux/arm64` along with `SHA256SUMS.txt`:

```bash
VERSION=$(curl -fsSL https://api.github.com/repos/rixlhq/snowid-postgres/releases/latest | sed -nE 's/.*"tag_name": *"([^"]+)".*/\1/p')
PG_MAJOR=19
ARCH=amd64

curl -fsSLO "https://github.com/rixlhq/snowid-postgres/releases/download/${VERSION}/pg_snowid-${VERSION}-pg${PG_MAJOR}-linux-${ARCH}.tar.gz"
curl -fsSLO "https://github.com/rixlhq/snowid-postgres/releases/download/${VERSION}/SHA256SUMS.txt"
grep "pg_snowid-${VERSION}-pg${PG_MAJOR}-linux-${ARCH}.tar.gz" SHA256SUMS.txt | sha256sum -c -
sudo tar -xzf "pg_snowid-${VERSION}-pg${PG_MAJOR}-linux-${ARCH}.tar.gz" -C /
```

Then enable the extension in `postgresql.conf` and restart PostgreSQL:

```ini
shared_preload_libraries = 'pg_snowid'
```

## PGXN

Install from source via the [PostgreSQL Extension Network (PGXN)](https://pgxn.org/dist/pg_snowid/) (requires a Rust toolchain and matching `cargo-pgrx` version):

```bash
pgxn install pg_snowid
```

Add `shared_preload_libraries = 'pg_snowid'` to `postgresql.conf` and restart PostgreSQL.

## Build from Source

Requires Rust (see `rust-version` in `Cargo.toml`) and `cargo-pgrx` matching the `pgrx` version in `Cargo.toml`:

```bash
git clone https://github.com/rixlhq/snowid-postgres.git
cd snowid-postgres
cargo pgrx install --release
```

Add `shared_preload_libraries = 'pg_snowid'` to `postgresql.conf` and restart PostgreSQL.

## Upgrading

After installing a newer version of the shared library and restarting PostgreSQL if required, run:

```sql
ALTER EXTENSION pg_snowid UPDATE;
```

## Development

```bash
cargo pgrx test pg18
cargo pgrx test pg19
cargo pgrx package
```
