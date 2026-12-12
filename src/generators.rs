//! Lock-free, insert-only table of per-table `SnowID` generators in shared memory.
//!
//! Generators are created on first use and never removed, so lookups need no
//! lock: each slot's key is published with a single atomic store after its
//! generator has been written, and readers observe it with an acquire load.
//! Generation itself only touches the generator's own (cache-line aligned)
//! atomic state, so backends using different tables never contend.

use std::cell::UnsafeCell;
use std::ffi::CStr;
use std::hint::spin_loop;
use std::mem::MaybeUninit;
use std::sync::atomic::{AtomicU32, Ordering};

use pgrx::pg_sys;
use pgrx::prelude::error;
use pgrx::shmem::PgSharedMemoryInitialization;
use snowid::SnowID;

pub const MAX_TABLES: usize = 1024;
const _: () = assert!(MAX_TABLES.is_power_of_two());
const SLOT_MASK: usize = MAX_TABLES - 1;

/// Key of a slot no table has claimed. Zero, so zeroed shared memory is an empty table.
const EMPTY: u32 = 0;
/// Set on a key once its generator is fully written.
const READY: u32 = 1;

/// Position of `AddinShmemInitLock` in `MainLWLockArray` (same as pgrx uses).
const ADDIN_SHMEM_INIT_LOCK: usize = 21;

/// The full table must not exceed `u32` key space: keys are `table_id << 1 | READY`.
pub const MAX_TABLE_ID: u32 = u32::MAX >> 1;

#[repr(C)]
struct Slots {
    /// `EMPTY`, `table_id << 1` while the claimer writes the generator, then `| READY`.
    /// Kept dense (4 bytes per slot) so probing stays within a few cache lines.
    keys: [AtomicU32; MAX_TABLES],
    /// Initialized exactly when the matching key has `READY` set.
    generators: [UnsafeCell<MaybeUninit<SnowID>>; MAX_TABLES],
}

impl Slots {
    /// Waits for a claimed slot to be published and returns its generator.
    #[inline]
    fn wait_ready(&self, slot: usize, mut key: u32) -> &SnowID {
        // The claimer runs no fallible code between claiming and publishing, so
        // this only spins for the few nanoseconds it takes to write a generator.
        while key & READY == 0 {
            spin_loop();
            key = self.keys[slot].load(Ordering::Acquire);
        }
        // SAFETY: `READY` (observed with acquire ordering) is stored with release
        // ordering only after the generator was written, and it is never rewritten.
        unsafe { (*self.generators[slot].get()).assume_init_ref() }
    }
}

/// Fibonacci hashing: spreads both sequential and clustered OIDs over the slots.
#[inline]
const fn probe(table_id: u32) -> impl Iterator<Item = usize> {
    let home = (table_id.wrapping_mul(0x9E37_79B9) >> (u32::BITS - MAX_TABLES.trailing_zeros())) as usize;
    ProbeIter { next: home, remaining: MAX_TABLES }
}

struct ProbeIter {
    next: usize,
    remaining: usize,
}

impl Iterator for ProbeIter {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        if self.remaining == 0 {
            return None;
        }
        self.remaining -= 1;
        let slot = self.next;
        self.next = (slot + 1) & SLOT_MASK;
        Some(slot)
    }
}

/// Returned by [`GeneratorTable::insert`] when all `MAX_TABLES` slots are taken.
pub struct TableFull;

pub struct GeneratorTable {
    name: &'static CStr,
    slots: UnsafeCell<*const Slots>,
}

// SAFETY: `slots` is written only by the shared-memory startup hook, before any
// query runs in this process; everything it points to is either atomic or
// published through release/acquire ordering on the slot keys.
unsafe impl Sync for GeneratorTable {}

impl GeneratorTable {
    pub const fn new(name: &'static CStr) -> Self {
        Self { name, slots: UnsafeCell::new(std::ptr::null()) }
    }

    #[inline]
    fn slots(&self) -> &Slots {
        // SAFETY: set once at shared-memory startup (see `Sync` above); the
        // segment stays mapped for the life of the process.
        let slots = unsafe { (*self.slots.get()).as_ref() };
        slots.unwrap_or_else(|| error!("pg_snowid must be loaded via shared_preload_libraries"))
    }

    /// Returns the generator for `table_id`, if one was created.
    #[inline]
    pub fn get(&self, table_id: u32) -> Option<&SnowID> {
        let slots = self.slots();
        let tag = table_id << 1;
        for slot in probe(table_id) {
            match slots.keys[slot].load(Ordering::Acquire) {
                EMPTY => return None,
                key if key & !READY == tag => return Some(slots.wait_ready(slot, key)),
                _ => {},
            }
        }
        None
    }

    /// Stores `generator` for `table_id`, or returns the one another backend
    /// stored first.
    #[cold]
    pub fn insert(&self, table_id: u32, generator: SnowID) -> Result<&SnowID, TableFull> {
        let slots = self.slots();
        let tag = table_id << 1;
        for slot in probe(table_id) {
            let key = &slots.keys[slot];
            match key.compare_exchange(EMPTY, tag, Ordering::Acquire, Ordering::Acquire) {
                Ok(_) => {
                    // SAFETY: winning the claim gives this backend exclusive write
                    // access to the slot; readers wait for `READY` before reading.
                    let generator = unsafe { (*slots.generators[slot].get()).write(generator) };
                    key.store(tag | READY, Ordering::Release);
                    return Ok(generator);
                },
                Err(current) if current & !READY == tag => return Ok(slots.wait_ready(slot, current)),
                Err(_) => {},
            }
        }
        Err(TableFull)
    }

    /// IDs of all tables with a generator, in slot order.
    pub fn table_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.slots()
            .keys
            .iter()
            .map(|key| key.load(Ordering::Acquire))
            .filter(|key| key & READY != 0)
            .map(|key| key >> 1)
    }
}

impl PgSharedMemoryInitialization for GeneratorTable {
    type Value = ();

    unsafe fn on_shmem_request(&'static self) {
        // SAFETY: the caller guarantees this runs inside `shmem_request_hook`.
        unsafe { pg_sys::RequestAddinShmemSpace(size_of::<Slots>()) };
    }

    unsafe fn on_shmem_startup(&'static self, (): ()) {
        // SAFETY: the caller guarantees this runs inside `shmem_startup_hook`, where
        // the main LWLock array is attached and `ShmemInitStruct` may be called.
        unsafe {
            let init_lock = &raw mut (*pg_sys::MainLWLockArray.add(ADDIN_SHMEM_INIT_LOCK)).lock;
            pg_sys::LWLockAcquire(init_lock, pg_sys::LWLockMode::LW_EXCLUSIVE);

            let mut found = false;
            let slots = pg_sys::ShmemInitStruct(self.name.as_ptr(), size_of::<Slots>(), &raw mut found).cast::<Slots>();
            assert!(slots.is_aligned(), "shared memory is not aligned");
            if !found {
                // All-zero is a valid empty table: every key is `EMPTY` and the
                // generators are `MaybeUninit`. Zeroing in place avoids building
                // the ~132 KiB table on the stack.
                slots.write_bytes(0, 1);
            }
            *self.slots.get() = slots;

            pg_sys::LWLockRelease(init_lock);
        }
    }
}
