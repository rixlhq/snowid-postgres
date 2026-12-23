# PostgreSQL with pg_snowid

The official `postgres` image with [pg_snowid](https://github.com/rixlhq/snowid-postgres) installed and preloaded. The extension generates Snowflake IDs inside PostgreSQL: time-sorted `bigint` primary keys, unique across up to 1,024 nodes.

Using CloudNativePG on Kubernetes? You want [`rixl/snowid-cloudnative-pg`](https://hub.docker.com/r/rixl/snowid-cloudnative-pg).

## Quick start

```bash
docker run -d --name postgres-snowid -e POSTGRES_PASSWORD=postgres -p 5432:5432 rixl/snowid-pg:19
docker exec -it postgres-snowid psql -U postgres
```

```sql
CREATE EXTENSION pg_snowid;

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

Every tag is built on `postgres:<version>-trixie` for `linux/amd64` and `linux/arm64`.

## Docker Compose

```yaml
services:
  postgres:
    image: rixl/snowid-pg:19
    environment:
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

Environment variables, init scripts and volumes work as they do in the [official image](https://hub.docker.com/_/postgres).

## Running more than one server

Every server starts as node `1`. If several servers generate IDs for the same data, give each one a different node ID from 0 to 1023. Set it again after every restart, before the first ID is generated:

```sql
SELECT snowid_set_node(5);
```

## More

- [Function reference](https://github.com/rixlhq/snowid-postgres/blob/main/docs/reference.md)
- [Source and issues](https://github.com/rixlhq/snowid-postgres)

Built by [Rixl](https://rixl.com). MIT licensed.
