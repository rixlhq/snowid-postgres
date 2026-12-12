mod generators;

use generators::{GeneratorTable, MAX_TABLE_ID, MAX_TABLES};
use pgrx::atomics::PgAtomic;
use pgrx::pg_shmem_init;
use pgrx::prelude::{error, pg_extern, pg_guard, pg_module_magic, pg_sys};
use snowid::{SnowID, base62};
use std::fmt::Write as _;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU32, Ordering};

pg_module_magic!();

const MAX_BATCH_SIZE: i32 = 100_000;
const DEFAULT_NODE_ID: u32 = 1;

/// Low bits of `NODE_STATE` hold the node ID.
const NODE_MASK: u32 = 0xFFFF;
/// Set in `NODE_STATE` once a generator has been created; the node ID is then fixed.
const NODE_FROZEN: u32 = 1 << 31;

// SAFETY: C-string literals are null-terminated and valid for static initialization
static NODE_STATE: PgAtomic<AtomicU32> = unsafe { PgAtomic::new(c"NODE_STATE") };
static GENERATORS: GeneratorTable = GeneratorTable::new(c"GENERATORS");

#[pg_guard]
pub extern "C-unwind" fn _PG_init() {
    pg_shmem_init!(NODE_STATE = AtomicU32::new(DEFAULT_NODE_ID));
    pg_shmem_init!(GENERATORS = ());
}

/// Sets node ID (0-1023) for this `PostgreSQL` instance
///
/// The node ID defaults to 1 and is not auto-derived from the host. Set a
/// unique node before generating IDs in multi-node deployments.
///
/// @param node - Node ID between 0 and 1023
/// @example SELECT `snowid_set_node`(5);
#[pg_extern]
fn snowid_set_node(node: i16) {
    if !(0..=1023).contains(&node) {
        error!("Node ID must be between 0 and 1023");
    }
    let node = u32::try_from(node).unwrap();
    let state = NODE_STATE.get();
    let mut current = state.load(Ordering::Acquire);
    loop {
        if current & NODE_MASK == node {
            return;
        }
        if current & NODE_FROZEN != 0 {
            error!("Node ID must be set before generating IDs; restart PostgreSQL to change it after generators have been created");
        }
        match state.compare_exchange_weak(current, node, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => return,
            Err(actual) => current = actual,
        }
    }
}

/// Gets current node ID
///
/// @returns Node ID (0-1023)
/// @example SELECT `snowid_get_node`();
#[pg_extern]
fn snowid_get_node() -> i16 {
    i16::try_from(NODE_STATE.get().load(Ordering::Acquire) & NODE_MASK).unwrap()
}

/// Generates unique `SnowID` for given table
///
/// Uses `SnowID`'s default logical timestamp generation. When the current
/// millisecond's sequence range is exhausted, generation advances the timestamp
/// component instead of waiting for the next wall-clock millisecond.
///
/// @param `table_id` - Unique positive integer ID for the table
/// @returns 64-bit unique time-sorted identifier
/// @example CREATE TABLE users (id bigint PRIMARY KEY DEFAULT `snowid_generate`(1));
#[pg_extern]
fn snowid_generate(table_id: pg_sys::Oid) -> i64 {
    let table_id = table_oid_to_id(table_id);
    with_table_generator(table_id, |sid| sid.generate().try_into().unwrap())
}

/// Tries to generate a unique `SnowID` for given table without logical timestamp advancement
///
/// Returns `NULL` instead of advancing the logical timestamp when the current
/// wall-clock millisecond's sequence range is exhausted or the generator's
/// logical timestamp is already ahead of wall-clock time.
///
/// @param `table_id` - Unique positive integer ID for the table
/// @returns 64-bit unique time-sorted identifier, or NULL when unavailable immediately
/// @example SELECT `snowid_try_generate`(1);
#[pg_extern]
fn snowid_try_generate(table_id: pg_sys::Oid) -> Option<i64> {
    let table_id = table_oid_to_id(table_id);
    with_table_generator(table_id, |sid| sid.try_generate().ok().map(|id| id.try_into().unwrap()))
}

/// Generates a batch of unique `SnowID`s for given table
///
/// Uses `SnowID`'s logical batch reservation. It always returns `count` IDs and
/// may advance timestamp components instead of waiting under sustained load.
///
/// @param `table_id` - Unique positive integer ID for the table
/// @param count - Number of IDs to generate
/// @returns Array of 64-bit unique time-sorted identifiers
/// @example SELECT unnest(`snowid_generate_batch`(1, 1000));
#[pg_extern]
fn snowid_generate_batch(table_id: pg_sys::Oid, count: i32) -> Vec<i64> {
    let table_id = table_oid_to_id(table_id);
    let count = validate_batch_count(count);
    let mut ids = vec![0_u64; count];
    with_table_generator(table_id, |sid| {
        sid.generate_batch(&mut ids);
    });
    ids.into_iter().map(|id| id.try_into().unwrap()).collect()
}

/// Tries to generate a batch of unique `SnowID`s without logical timestamp advancement
///
/// Returns as many IDs as can be reserved immediately from the wall-clock
/// millisecond. The returned array can contain fewer than `count` IDs.
///
/// @param `table_id` - Unique positive integer ID for the table
/// @param count - Maximum number of IDs to generate
/// @returns Array of immediately available 64-bit unique time-sorted identifiers
/// @example SELECT unnest(`snowid_try_generate_batch`(1, 1000));
#[pg_extern]
fn snowid_try_generate_batch(table_id: pg_sys::Oid, count: i32) -> Vec<i64> {
    let table_id = table_oid_to_id(table_id);
    let count = validate_batch_count(count);
    let mut ids = vec![0_u64; count];
    let written = with_table_generator(table_id, |sid| sid.try_generate_batch(&mut ids));
    ids.truncate(written);
    ids.into_iter().map(|id| id.try_into().unwrap()).collect()
}

/// Generates unique base62-encoded `SnowID` for given table
///
/// Uses the same logical timestamp generation behavior as `snowid_generate`.
///
/// @param `table_id` - Unique positive integer ID for the table
/// @returns base62-encoded unique time-sorted identifier (VARCHAR(11))
/// @example CREATE TABLE users (id VARCHAR(11) PRIMARY KEY DEFAULT `snowid_generate_base62`(1));
#[pg_extern]
fn snowid_generate_base62(table_id: pg_sys::Oid) -> String {
    let table_id = table_oid_to_id(table_id);
    with_table_generator(table_id, SnowID::generate_base62)
}

/// Tries to generate a base62-encoded `SnowID` without logical timestamp advancement
///
/// Returns `NULL` instead of advancing the logical timestamp when an ID cannot
/// be generated immediately from wall-clock time.
///
/// @param `table_id` - Unique positive integer ID for the table
/// @returns base62-encoded unique time-sorted identifier, or NULL when unavailable immediately
/// @example SELECT `snowid_try_generate_base62`(1);
#[pg_extern]
fn snowid_try_generate_base62(table_id: pg_sys::Oid) -> Option<String> {
    let table_id = table_oid_to_id(table_id);
    with_table_generator(table_id, |sid| sid.try_generate().ok().map(base62::encode))
}

fn table_oid_to_id(table_id: pg_sys::Oid) -> u32 {
    let table_id = table_id.to_u32();
    if table_id == 0 || table_id > MAX_TABLE_ID {
        error!("Table ID must be a positive number");
    }
    table_id
}

fn validate_batch_count(count: i32) -> usize {
    if count < 0 {
        error!("Batch count must be non-negative");
    }
    if count > MAX_BATCH_SIZE {
        error!("Batch count must not exceed {}", MAX_BATCH_SIZE);
    }
    usize::try_from(count).unwrap()
}

/// Decodes IDs. Node-independent: every generator shares the default layout and epoch.
static EXTRACTOR: LazyLock<SnowID> = LazyLock::new(|| SnowID::new(u16::try_from(DEFAULT_NODE_ID).unwrap()).unwrap());

/// Creates the generator for a table on first use, fixing the node ID.
#[cold]
fn create_generator(table_id: u32) -> &'static SnowID {
    let node_id = NODE_STATE.get().fetch_or(NODE_FROZEN, Ordering::AcqRel) & NODE_MASK;
    let Ok(snowid) = SnowID::new(u16::try_from(node_id).unwrap()) else {
        error!("Failed to create SnowID generator for node {}", node_id);
    };
    GENERATORS
        .insert(table_id, snowid)
        .unwrap_or_else(|_| error!("Failed to insert generator for table ID {}, map is full", table_id))
}

/// Runs the provided function with the generator for the given table id,
/// creating it on first use. Lock-free: see `generators`.
#[inline]
fn with_table_generator<R>(table_id: u32, f: impl FnOnce(&SnowID) -> R) -> R {
    f(GENERATORS.get(table_id).unwrap_or_else(|| create_generator(table_id)))
}

/// Gets timestamp from `SnowID`
///
/// @param id - Snowflake ID
/// @returns Milliseconds since the `SnowID` epoch (2024-01-01 00:00:00 UTC)
/// @example SELECT `snowid_get_timestamp`(151819733950271234);
#[pg_extern]
fn snowid_get_timestamp(id: i64) -> i64 {
    if id < 0 {
        error!("ID must be non-negative");
    }
    let id_u64: u64 = u64::try_from(id).unwrap();

    EXTRACTOR.extract.timestamp(id_u64).try_into().unwrap()
}

/// Gets timestamp from base62-encoded `SnowID`
///
/// @param `encoded_id` - Base62-encoded `SnowID`
/// @returns Milliseconds since the `SnowID` epoch (2024-01-01 00:00:00 UTC)
/// @example SELECT `snowid_get_timestamp_base62`('2qPfVQh7Jw9');
#[pg_extern]
fn snowid_get_timestamp_base62(encoded_id: &str) -> i64 {
    match base62::decode(encoded_id) {
        Ok(id) => EXTRACTOR.extract.timestamp(id).try_into().unwrap(),
        Err(e) => error!("Failed to decode base62 ID: {}", e),
    }
}

/// Shows `SnowID` statistics (generators, `table_id`s, node ID)
///
/// @returns Statistics about `SnowID` usage
/// @example SELECT `snowid_stats`();
#[pg_extern]
fn snowid_stats() -> String {
    let mut table_ids: Vec<u32> = GENERATORS.table_ids().collect();
    table_ids.sort_unstable();
    let mut stats = String::from("SnowID Statistics:\n");
    let _ = writeln!(stats, "Total Generators: {}", table_ids.len());
    let _ = writeln!(stats, "Generators:");

    for table_id in table_ids {
        let _ = writeln!(stats, "- Table ID: {table_id}");
    }

    let _ = write!(
        stats,
        "Current Node ID: {}\n\
         Max Tables Supported: {}",
        snowid_get_node(),
        MAX_TABLES
    );
    stats
}

#[cfg(any(test, feature = "pg_test"))]
#[pgrx::pg_schema]
mod tests {
    use super::*;
    use pgrx::prelude::pg_test;

    // Tests share one server (and its shared memory), so each uses its own table IDs.

    fn oid(table_id: u32) -> pg_sys::Oid {
        pg_sys::Oid::from(table_id)
    }

    fn assert_strictly_increasing(ids: &[i64]) {
        assert!(ids.windows(2).all(|w| w[0] < w[1]), "IDs are not strictly increasing");
    }

    #[pg_test]
    fn test_generate_is_strictly_increasing() {
        let ids: Vec<i64> = (0..20_000).map(|_| snowid_generate(oid(101))).collect();
        assert_strictly_increasing(&ids);
    }

    #[pg_test]
    fn test_batches_continue_the_sequence() {
        let first = snowid_generate(oid(102));
        let batch = snowid_generate_batch(oid(102), 10_000);
        let after = snowid_generate(oid(102));
        assert_eq!(batch.len(), 10_000);
        assert_strictly_increasing(&[&[first][..], &batch, &[after]].concat());
    }

    #[pg_test]
    fn test_try_variants_never_run_ahead_and_stay_ordered() {
        let first = snowid_try_generate(oid(103)).expect("a fresh generator has sequences left");
        let batch = snowid_try_generate_batch(oid(103), 100_000);
        assert!(batch.len() < 100_000, "one millisecond cannot hold 100k IDs");
        let now = snowid_get_timestamp(snowid_generate(oid(104)));
        assert!(batch.iter().all(|&id| snowid_get_timestamp(id) <= now));
        assert_strictly_increasing(&[&[first][..], &batch].concat());
    }

    #[pg_test]
    fn test_empty_batches() {
        assert_eq!(snowid_generate_batch(oid(105), 0), Vec::<i64>::new());
        assert_eq!(snowid_try_generate_batch(oid(105), 0), Vec::<i64>::new());
    }

    #[pg_test]
    fn test_timestamps_and_base62() {
        let epoch = 1_704_067_200_000_i64;
        let before =
            i64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis()).unwrap() - epoch;
        let id = snowid_generate(oid(106));
        let encoded = snowid_generate_base62(oid(106));
        let after = i64::try_from(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis()).unwrap() - epoch;

        let ts = snowid_get_timestamp(id);
        assert!((before..=after).contains(&ts), "{ts} not in {before}..={after}");
        let ts62 = snowid_get_timestamp_base62(&encoded);
        assert!((ts..=after).contains(&ts62), "{ts62} not in {ts}..={after}");
        assert_eq!(snowid_get_timestamp_base62(&base62::encode(u64::try_from(id).unwrap())), ts);
        assert!(snowid_try_generate_base62(oid(106)).is_some());
    }

    #[pg_test]
    fn test_generators_are_listed_in_stats() {
        snowid_generate(oid(107));
        snowid_generate(oid(108));
        let stats = snowid_stats();
        assert!(stats.contains("- Table ID: 107\n"), "{stats}");
        assert!(stats.contains("- Table ID: 108\n"), "{stats}");
    }

    #[pg_test]
    fn test_concurrent_first_use_shares_one_generator() {
        // Exercises the lock-free insert race directly (no Postgres calls on these threads).
        let tables = [301_u32, 302, 303, 304];
        let ptrs: Vec<Vec<usize>> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..16)
                .map(|_| {
                    scope.spawn(move || {
                        tables
                            .iter()
                            .map(|&table_id| {
                                let generator = GENERATORS.insert(table_id, SnowID::new(1).unwrap()).ok().unwrap();
                                std::ptr::from_ref(generator) as usize
                            })
                            .collect()
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert!(ptrs.iter().all(|p| *p == ptrs[0]), "threads got different generators for the same table");
        for (table_id, ptr) in tables.iter().zip(&ptrs[0]) {
            assert_eq!(std::ptr::from_ref(GENERATORS.get(*table_id).unwrap()) as usize, *ptr);
        }
    }

    #[pg_test]
    fn test_set_node_to_current_value_is_allowed() {
        snowid_generate(oid(109));
        snowid_set_node(snowid_get_node());
    }

    #[pg_test(error = "Node ID must be set before generating IDs; restart PostgreSQL to change it after generators have been created")]
    fn test_set_node_after_generating_fails() {
        snowid_generate(oid(110));
        snowid_set_node((snowid_get_node() + 1) % 1024);
    }

    #[pg_test(error = "Node ID must be between 0 and 1023")]
    fn test_set_node_out_of_range() {
        snowid_set_node(1024);
    }

    #[pg_test(error = "Table ID must be a positive number")]
    fn test_zero_table_id() {
        snowid_generate(oid(0));
    }

    #[pg_test(error = "Table ID must be a positive number")]
    fn test_table_id_above_max() {
        snowid_generate(oid(MAX_TABLE_ID + 1));
    }

    #[pg_test(error = "Batch count must be non-negative")]
    fn test_negative_batch() {
        snowid_generate_batch(oid(111), -1);
    }

    #[pg_test(error = "Batch count must not exceed 100000")]
    fn test_oversized_batch() {
        snowid_generate_batch(oid(111), MAX_BATCH_SIZE + 1);
    }

    #[pg_test(error = "ID must be non-negative")]
    fn test_negative_id_timestamp() {
        snowid_get_timestamp(-1);
    }
}

/// This module is required by `cargo pgrx test` invocations.
/// It must be visible at the root of your extension crate.
#[cfg(test)]
pub mod pg_test {
    pub fn setup(_options: Vec<&str>) {
        // perform one-off initialization when the pg_test framework starts
    }

    #[must_use]
    pub fn postgresql_conf_options() -> Vec<&'static str> {
        // Shared memory is only available when the library is preloaded.
        vec!["shared_preload_libraries = 'pg_snowid'"]
    }
}
