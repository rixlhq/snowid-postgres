# CloudNativePG with pg_snowid

A [CloudNativePG](https://cloudnative-pg.io/) PostgreSQL image with [pg_snowid](https://github.com/rixlhq/snowid-postgres) installed. The extension generates Snowflake IDs inside PostgreSQL: time-sorted `bigint` primary keys, unique across up to 1,024 nodes.

Not on Kubernetes? You want [`rixl/snowid-pg`](https://hub.docker.com/r/rixl/snowid-pg).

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

## More

- [Function reference](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md)
- [Source and issues](https://github.com/rixlhq/snowid-postgres)

Built by [Rixl](https://rixl.com). MIT licensed.
