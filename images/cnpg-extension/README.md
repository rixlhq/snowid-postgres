# pg_snowid extension image for CloudNativePG

[pg_snowid](https://github.com/rixlhq/snowid-postgres) packaged as a [CloudNativePG image volume extension](https://cloudnative-pg.io/documentation/current/imagevolume_extensions/). The extension generates Snowflake IDs inside PostgreSQL: time-sorted `bigint` primary keys, unique across up to 1,024 nodes.

The image holds only the extension files. You keep the stock CloudNativePG PostgreSQL image and update PostgreSQL and pg_snowid separately.

## Requirements

- CloudNativePG 1.27 or later
- PostgreSQL 18 or later
- Kubernetes with the `ImageVolume` feature (on by default from 1.35) and a container runtime that supports it, such as containerd 2.1 or later

On older clusters, use [`rixl/snowid-cloudnative-pg`](https://hub.docker.com/r/rixl/snowid-cloudnative-pg) instead.

## Quick start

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

The image's major version must match the PostgreSQL major version in `imageName`. Changing the extension image restarts the instances one by one.

To upgrade pg_snowid in a database after changing the image, run `ALTER EXTENSION pg_snowid UPDATE;`, or set `version` on the extension in a CloudNativePG `Database` resource.

## Tags

| Tag | Contents |
| --- | --- |
| `<version>-19`, for example `3.4.3-19` | That pg_snowid release for PostgreSQL 19. Never re-pushed. |
| `<version>-18` | The same for PostgreSQL 18 |
| `19`, `18` | The latest release for that major version |

Pin a `<version>-<major>` tag, or a digest, in production. Every tag is built for `linux/amd64` and `linux/arm64`.

## Layout

```text
/lib/pg_snowid.so
/share/extension/pg_snowid.control
/share/extension/pg_snowid--*.sql
/licenses/pg_snowid/LICENSE
```

These are CloudNativePG's default `dynamic_library_path` and `extension_control_path` locations, so the cluster spec needs no path settings. The library needs glibc 2.38 or later and has no other dependencies, so it runs on the Debian trixie based CloudNativePG images.

## More

- [Function reference](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md)
- [Source and issues](https://github.com/rixlhq/snowid-postgres)

Built by [Rixl](https://rixl.com). MIT licensed.
