# pg_snowid reference

## Functions

| Function | Returns | Description |
| --- | --- | --- |
| `snowid_generate(table_id)` | `bigint` | A new ID |
| `snowid_generate_base62(table_id)` | `text` | A new ID in Base62 |
| `snowid_generate_batch(table_id, count)` | `bigint[]` | Exactly `count` new IDs |
| `snowid_try_generate(table_id)` | `bigint` | A new ID, or `NULL` if none is available this millisecond |
| `snowid_try_generate_base62(table_id)` | `text` | The same, in Base62 |
| `snowid_try_generate_batch(table_id, count)` | `bigint[]` | As many IDs as are available this millisecond, up to `count` |
| `snowid_get_timestamp(id)` | `bigint` | Milliseconds since 2024-01-01 UTC |
| `snowid_get_timestamp_base62(encoded_id)` | `bigint` | The same, from a Base62 ID |
| `snowid_set_node(node)` | `void` | Sets this server's node ID |
| `snowid_get_node()` | `smallint` | This server's node ID |
| `snowid_stats()` | `text` | Active generators, node ID and capacity |

## Limits

| Limit | Value |
| --- | --- |
| Table IDs | 1 to 2,147,483,647, with up to 1,024 in use per server |
| Node IDs | 0 to 1023 |
| IDs per millisecond | 4,096 per generator, before timestamps run ahead of the clock |
| Batch size | 0 to 100,000 |
| Last timestamp | September 2093, when IDs outgrow a signed `bigint` |

## Table IDs

A table ID is a number you choose. Use a different one for each table:

```sql
CREATE TABLE users (
    id    bigint PRIMARY KEY DEFAULT snowid_generate(1),
    email text NOT NULL UNIQUE
);

CREATE TABLE posts (
    id      bigint PRIMARY KEY DEFAULT snowid_generate(2),
    user_id bigint NOT NULL REFERENCES users (id),
    title   text NOT NULL
);
```

IDs are unique within a table ID. Because generators are independent, a user and a post can end up with the same number. If IDs must be unique across several tables, use the same table ID for all of them.

## Node IDs

Every server starts as node `1`. The extension never derives a node ID from the hostname or IP address. If several servers generate IDs for the same data, set a different one on each:

```sql
SELECT snowid_set_node(5);
SELECT snowid_get_node();
```

- The node ID is held in shared memory and returns to `1` when PostgreSQL restarts. Set it again before the first ID is generated.
- It is fixed once the first ID has been generated. After that, setting a different value raises an error, and setting the current value does nothing.

## Base62 IDs

```sql
CREATE TABLE links (
    id  varchar(11) PRIMARY KEY DEFAULT snowid_generate_base62(3),
    url text NOT NULL
);
```

Base62 uses `0-9`, `A-Z` and `a-z`. IDs are 10 characters long today and grow to 11 in 2030, so size columns for 11.

Text doesn't always sort in the order IDs were created: it depends on the column's collation, and on every ID having the same length. If you sort or paginate by ID, store the `bigint`.

## Bursts and clock time

When a generator has used its 4,096 IDs for a millisecond, `snowid_generate` moves on to the next millisecond without waiting for it. IDs stay unique and in order, but under sustained load their timestamps can run ahead of the clock.

If that isn't acceptable, use the `snowid_try_generate` functions. They return `NULL`, or a shorter batch, instead of running ahead:

```sql
SELECT snowid_try_generate(1);
SELECT unnest(snowid_try_generate_batch(1, 1000));
```

## Batches

Reserve IDs in one call when you load many rows:

```sql
SELECT unnest(snowid_generate_batch(1, 1000));
```

## Reading the timestamp

Timestamps count from 2024-01-01 UTC. Add `1704067200000` to get Unix milliseconds:

```sql
SELECT to_timestamp((snowid_get_timestamp(151819733950271234) + 1704067200000) / 1000.0);
-- 2025-02-22 22:37:25.248+00

SELECT snowid_get_timestamp_base62('BDKpYLONVK');
-- 36196645248
```

## How it works

At startup the extension reserves about 132 KiB of shared memory with room for 1,024 generators. The first call for a table ID claims a slot with an atomic compare-and-swap. Later calls find that slot by hashing the table ID, without taking a lock.

Sessions writing to different tables use different generators, so they don't contend. Sessions sharing a table ID update the same atomic state.
