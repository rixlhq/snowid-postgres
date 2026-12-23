# Installing pg_snowid

The extension keeps its generators in shared memory, so PostgreSQL has to load it at startup through `shared_preload_libraries`. The Docker image does this for you. With every other method you add one line of configuration and restart.

## Docker

[`rixl/snowid-pg`](https://hub.docker.com/r/rixl/snowid-pg) is the official `postgres` image with the extension installed and preloaded:

```bash
docker run -d --name postgres-snowid -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
```

Tags follow PostgreSQL versions: `19` and `18` for the latest minor release, or a pinned version such as `18.7`. Images are built for `amd64` and `arm64`.

## CloudNativePG

With CloudNativePG 1.27 or later, PostgreSQL 18 or later, and Kubernetes image volumes, keep the stock PostgreSQL image and add [`rixl/snowid-cnpg-extension`](https://hub.docker.com/r/rixl/snowid-cnpg-extension) as an extension:

```yaml
apiVersion: postgresql.cnpg.io/v1
kind: Cluster
metadata:
  name: app-db
spec:
  instances: 3
  imageName: ghcr.io/cloudnative-pg/postgresql:19-standard-trixie
  postgresql:
    shared_preload_libraries:
      - pg_snowid
    extensions:
      - name: pg_snowid
        image:
          reference: rixl/snowid-cnpg-extension:19
  bootstrap:
    initdb:
      database: app
      owner: app
      postInitApplicationSQL:
        - CREATE EXTENSION IF NOT EXISTS pg_snowid;
  storage:
    size: 20Gi
```

The extension image's major version must match PostgreSQL's. Pin a release tag such as `3.4.3-19` in production. See the [image README](../images/cnpg-extension/README.md) for requirements and tags.

On older clusters, use the full image [`rixl/snowid-cloudnative-pg`](https://hub.docker.com/r/rixl/snowid-cloudnative-pg) as `imageName` instead, with the same `shared_preload_libraries` entry and no `extensions` block. It is being phased out (see its [README](../images/cloudnative-pg/README.md#deprecation)).

## Linux binaries

Each [GitHub release](https://github.com/rixlhq/snowid-postgres/releases/latest) has tarballs for PostgreSQL 18 and 19 on `amd64` and `arm64`. Set `PG_MAJOR` and `ARCH` to match your server:

```bash
VERSION=$(curl -fsSL https://api.github.com/repos/rixlhq/snowid-postgres/releases/latest | sed -nE 's/.*"tag_name": *"([^"]+)".*/\1/p')
PG_MAJOR=19
ARCH=amd64

curl -fsSLO "https://github.com/rixlhq/snowid-postgres/releases/download/${VERSION}/pg_snowid-${VERSION}-pg${PG_MAJOR}-linux-${ARCH}.tar.gz"
curl -fsSLO "https://github.com/rixlhq/snowid-postgres/releases/download/${VERSION}/SHA256SUMS.txt"
grep "pg_snowid-${VERSION}-pg${PG_MAJOR}-linux-${ARCH}.tar.gz" SHA256SUMS.txt | sha256sum -c -
sudo tar -xzf "pg_snowid-${VERSION}-pg${PG_MAJOR}-linux-${ARCH}.tar.gz" -C /
```

Then [preload the library](#preload-the-library).

## PGXN

[PGXN](https://pgxn.org/dist/pg_snowid/) builds from source, so it needs Rust and the version of `cargo-pgrx` that matches `pgrx` in `Cargo.toml`:

```bash
pgxn install pg_snowid
```

Then [preload the library](#preload-the-library).

## Build from source

The Rust and `pgrx` versions are listed in `Cargo.toml`. Install the `cargo-pgrx` version that matches, then:

```bash
git clone https://github.com/rixlhq/snowid-postgres.git
cd snowid-postgres
cargo pgrx install --release
```

Then [preload the library](#preload-the-library).

## Preload the library

Add the extension to `postgresql.conf` and restart PostgreSQL:

```ini
shared_preload_libraries = 'pg_snowid'
```

Then enable it in each database that needs it:

```sql
CREATE EXTENSION pg_snowid;
```

## Upgrading

Install the new version, restart PostgreSQL so it loads the new library, then run this in each database:

```sql
ALTER EXTENSION pg_snowid UPDATE;
```

## Development

```bash
cargo pgrx test pg18
cargo pgrx test pg19
cargo pgrx package
```
