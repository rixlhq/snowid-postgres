# CloudNativePG with pg_snowid

A [CloudNativePG](https://cloudnative-pg.io/) PostgreSQL image with [pg_snowid](https://github.com/rixlhq/snowid-postgres) installed. The extension generates Snowflake IDs inside PostgreSQL: time-sorted `bigint` primary keys, unique across up to 1,024 nodes.

Not on Kubernetes? You want [`rixl/snowid-pg`](https://hub.docker.com/r/rixl/snowid-pg).

On CloudNativePG 1.27 or later with PostgreSQL 18 or later, use the extension image [`rixl/snowid-cnpg-extension`](https://hub.docker.com/r/rixl/snowid-cnpg-extension) with the stock CloudNativePG image instead. This image is being phased out: see [Deprecation](#deprecation).

## Quick start

Set the image, preload the library and create the extension:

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

Then use it as a column default:

```sql
CREATE TABLE users (
    id    bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);
```

The `1` is a table ID. Give each table its own number.

## Tags

| PostgreSQL | Latest minor | Pinned |
| --- | --- | --- |
| 19 | `19` | `19.0` |
| 18 | `18` | `18.7`, `18.6`, `18.4`, `18.3`, `18.2`, `18.1` |

Every tag is built on `ghcr.io/cloudnative-pg/postgresql:<version>-standard-trixie` for `linux/amd64` and `linux/arm64`.

## Node IDs

A single cluster needs no setup, because only its primary generates IDs.

If several clusters generate IDs for the same data, give each one a different node ID from 0 to 1023. Set it again after every restart or failover, before the first ID is generated:

```sql
SELECT snowid_set_node(5);
```

## Deprecation

[`rixl/snowid-cnpg-extension`](https://hub.docker.com/r/rixl/snowid-cnpg-extension) replaces this image. It adds pg_snowid to the stock CloudNativePG image through an image volume, so a new PostgreSQL minor release no longer needs a new pg_snowid image.

1. **Now:** both images are published with every pg_snowid release.
2. **Once Rixl's own clusters run the extension image:** this image is no longer built. New pg_snowid releases and new PostgreSQL minor versions get no new tags.
3. **Existing tags stay on Docker Hub.** They are not deleted, so clusters and recovery jobs that pin them keep working.

To switch, set `imageName` to `ghcr.io/cloudnative-pg/postgresql:<same version>-standard-trixie` and add the `extensions` entry from the [extension image README](https://hub.docker.com/r/rixl/snowid-cnpg-extension). Keep the same PostgreSQL major version: CloudNativePG then replaces the instances one by one, without `pg_upgrade`.

## More

- [Function reference](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md)
- [Source and issues](https://github.com/rixlhq/snowid-postgres)

Built by [Rixl](https://rixl.com). MIT licensed.
