# Usage & Architecture Reference

## Node ID Configuration

If `snowid_set_node` is not called, `pg_snowid` defaults to node ID `1` (it is never auto-derived from hostname or IP). In multi-node or sharded deployments, assign a unique node ID (`0`–`1023`) on each PostgreSQL instance before generating IDs:

```sql
SELECT snowid_set_node(5);
SELECT snowid_get_node();
```

Once the first generator is initialized on an instance, the node ID is frozen until PostgreSQL restarts. Calling `snowid_set_node` with a different value after that raises an error; calling it with the current value is a no-op.

## Table IDs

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
    title text NOT NULL
);

CREATE TABLE media_assets (
    id varchar(11) PRIMARY KEY DEFAULT snowid_generate_base62(3),
    storage_key text NOT NULL
);
```

Up to `1,024` distinct `table_id` generators are supported per PostgreSQL server. If your workload needs more, open an issue on [GitHub](https://github.com/rixlhq/snowid-postgres/issues).

## Logical vs. Wall-Clock Generation

By default, `snowid_generate` and `snowid_generate_base62` use SnowID 3.1 logical timestamp generation. When a generator exhausts the current millisecond's `4,096` sequence slots, it advances the logical timestamp instead of waiting for the next wall-clock millisecond. IDs remain unique, monotonic, and time-sorted for that generator without hot-path stalls under burst load.

If you require strict wall-clock timestamps (never running ahead of system time), use the `try_*` functions. They return `NULL` when the current millisecond is exhausted or the generator is already ahead of wall-clock time:

```sql
SELECT snowid_try_generate(1);
SELECT snowid_try_generate_base62(1);
```

## Batch Generation

Reserve up to `100,000` monotonic IDs in one call for bulk inserts or `COPY` pipelines:

```sql
-- Always returns count IDs (may advance logical timestamp)
SELECT unnest(snowid_generate_batch(1, 1000));

-- Returns only IDs immediately available from wall-clock time
SELECT unnest(snowid_try_generate_batch(1, 1000));
```

## Timestamps & Runtime Stats

`snowid_get_timestamp` and `snowid_get_timestamp_base62` return milliseconds since the SnowID epoch `2024-01-01T00:00:00Z` (`1704067200000` Unix ms):

```sql
SELECT snowid_get_timestamp(151819733950271234);
SELECT snowid_get_timestamp_base62('2qPfVQh7Jw9');

-- Convert directly to PostgreSQL timestamptz
SELECT to_timestamp((snowid_get_timestamp(151819733950271234) + 1704067200000) / 1000.0);

-- Inspect active generators, node ID, and capacity
SELECT snowid_stats();
```

## Shared-Memory Architecture

- **Fixed shared-memory table:** At PostgreSQL startup (`_PG_init`), `pg_snowid` reserves a ~132 KiB shared-memory segment holding up to `1,024` per-table `SnowID` generators.
- **Lock-free lookups & lazy creation:** Slots are probed with Fibonacci hashing (`table_id * 0x9E3779B9`). First-use initialization claims a slot via atomic compare-and-swap and publishes it with release/acquire ordering; subsequent lookups take zero locks.
- **Contention isolation:** Each `table_id` owns its own atomic state, so concurrent inserts into different tables never contend. Keep `table_id` distinct per table or shard for maximum throughput.
