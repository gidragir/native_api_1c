//! Test doubles for the objects provided by the 1C platform.
//!
//! The library receives only `&MemoryManager` and `&Connection`, whose
//! provenance covers a single vtable pointer. Mock state therefore lives in
//! thread-local registries keyed by the object address, not in trailing fields.

use std::{
    alloc::{Layout, alloc, dealloc},
    cell::RefCell,
    collections::BTreeMap,
    ffi::{c_long, c_ulong, c_ushort, c_void},
    ptr,
};

use proptest::prelude::ProptestConfig;

use super::{
    connection::{Connection, ConnectionVTable},
    memory_manager::{MemoryManager, MemoryManagerVTable},
    provided_types::TVariant,
    string_utils::{from_os_string, get_str},
};

/// Alignment of the blocks handed out by the mock, enough for any buffer the
/// library writes into platform memory
const BLOCK_ALIGN: usize = 8;

#[derive(Default)]
struct MemoryState {
    live: Vec<(*mut u8, Layout)>,
    requested: Vec<usize>,
    alloc_count: usize,
    free_count: usize,
    fail_next: bool,
}

impl MemoryState {
    fn allocate(&mut self, size: usize) -> Option<*mut u8> {
        self.requested.push(size);
        if std::mem::take(&mut self.fail_next) {
            return None;
        }
        // zero-sized requests still need a unique block
        let layout = Layout::from_size_align(size.max(1), BLOCK_ALIGN).ok()?;
        // SAFETY: `layout` has a non-zero size
        let block = unsafe { alloc(layout) };
        if block.is_null() {
            return None;
        }
        self.live.push((block, layout));
        self.alloc_count += 1;
        Some(block)
    }

    fn release(&mut self, block: *mut u8) {
        let Some(index) = self.live.iter().position(|(live, _)| *live == block)
        else {
            panic!("free_memory: unknown or already freed pointer {block:p}");
        };
        let (block, layout) = self.live.swap_remove(index);
        // SAFETY: `block` was returned by `alloc` with `layout`; it has just
        // been removed from `live`, so it is freed exactly once
        unsafe { dealloc(block, layout) };
        self.free_count += 1;
    }
}

thread_local! {
    static MEMORY_STATES: RefCell<BTreeMap<usize, MemoryState>> =
        const { RefCell::new(BTreeMap::new()) };
    static CONNECTION_STATES: RefCell<BTreeMap<usize, ConnectionState>> =
        const { RefCell::new(BTreeMap::new()) };
}

fn with_memory_state<R>(
    address: usize,
    f: impl FnOnce(&mut MemoryState) -> R,
) -> R {
    MEMORY_STATES.with_borrow_mut(|states| {
        f(states
            .get_mut(&address)
            .expect("unknown MockMemoryManager on this thread"))
    })
}

/// # Safety
/// `memory` must be valid for writes of one pointer.
unsafe extern "system" fn mock_alloc_memory(
    this: &MemoryManager,
    memory: *mut *mut c_void,
    size: c_ulong,
) -> bool {
    let Ok(size) = usize::try_from(size) else {
        return false;
    };
    let address = ptr::from_ref(this).addr();
    let Some(block) = with_memory_state(address, |state| state.allocate(size))
    else {
        return false;
    };
    // SAFETY: the caller passes a writable out-pointer
    unsafe { memory.write(block.cast()) };
    true
}

/// # Safety
/// `memory` must be valid for reads and writes of one pointer.
unsafe extern "system" fn mock_free_memory(
    this: &MemoryManager,
    memory: *mut *mut c_void,
) {
    // SAFETY: the caller passes a readable pointer to the block pointer
    let block = unsafe { memory.read() };
    let address = ptr::from_ref(this).addr();
    with_memory_state(address, |state| state.release(block.cast()));
    // SAFETY: the caller passes a writable pointer to the block pointer
    unsafe { memory.write(ptr::null_mut()) };
}

static MEMORY_VTABLE: MemoryManagerVTable = MemoryManagerVTable {
    dtor: 0,
    #[cfg(target_family = "unix")]
    dtor2: 0,
    alloc_memory: mock_alloc_memory,
    free_memory: mock_free_memory,
};

/// `IMemoryManager` double backed by the Rust allocator. Panics (aborting the
/// test, as the call crosses an `extern "system"` boundary) on a double free or
/// on a pointer it did not allocate.
pub(crate) struct MockMemoryManager {
    object: *mut MemoryManager,
}

impl MockMemoryManager {
    pub(crate) fn new() -> Self {
        let object = Box::into_raw(Box::new(MemoryManager {
            vptr: &MEMORY_VTABLE,
        }));
        MEMORY_STATES.with_borrow_mut(|states| {
            states.insert(object.addr(), MemoryState::default())
        });
        Self { object }
    }

    /// The object to hand over to the library
    pub(crate) fn manager(&self) -> &MemoryManager {
        // SAFETY: `object` comes from `Box::into_raw` and is freed only in
        // `Drop`, which cannot run while `self` is borrowed
        unsafe { &*self.object }
    }

    fn state<R>(&self, f: impl FnOnce(&mut MemoryState) -> R) -> R {
        with_memory_state(self.object.addr(), f)
    }

    /// Number of blocks allocated and not yet freed
    pub(crate) fn live_allocations(&self) -> usize {
        self.state(|state| state.live.len())
    }

    /// Number of successful allocations
    pub(crate) fn alloc_count(&self) -> usize {
        self.state(|state| state.alloc_count)
    }

    /// Number of successful frees
    pub(crate) fn free_count(&self) -> usize {
        self.state(|state| state.free_count)
    }

    /// Sizes in bytes of all allocation requests, including failed ones
    pub(crate) fn requested_sizes(&self) -> Vec<usize> {
        self.state(|state| state.requested.clone())
    }

    /// Makes the next allocation fail, simulating out of memory
    pub(crate) fn set_fail_next(&self, fail: bool) {
        self.state(|state| state.fail_next = fail);
    }
}

impl Drop for MockMemoryManager {
    fn drop(&mut self) {
        let state = MEMORY_STATES
            .with_borrow_mut(|states| states.remove(&self.object.addr()));
        // blocks still owned by the "platform" are reclaimed here; tests check
        // for leaks through `live_allocations` before dropping the mock
        for (block, layout) in state.into_iter().flat_map(|state| state.live) {
            // SAFETY: `block` was returned by `alloc` with `layout` and was
            // never released, otherwise it would not be in `live`
            unsafe { dealloc(block, layout) };
        }
        // SAFETY: `object` comes from `Box::into_raw` and is dropped once
        drop(unsafe { Box::from_raw(self.object) });
    }
}

/// Arguments of an `AddError` call
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MockError {
    pub(crate) code: u16,
    pub(crate) source: String,
    pub(crate) description: String,
    pub(crate) scode: c_long,
}

/// Arguments of an `ExternalEvent` call
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MockEvent {
    pub(crate) caller: String,
    pub(crate) name: String,
    pub(crate) data: String,
}

#[derive(Default)]
struct ConnectionState {
    errors: Vec<MockError>,
    events: Vec<MockEvent>,
    event_buffer_depth: c_long,
}

fn with_connection_state<R>(
    address: usize,
    f: impl FnOnce(&mut ConnectionState) -> R,
) -> R {
    CONNECTION_STATES.with_borrow_mut(|states| {
        f(states
            .get_mut(&address)
            .expect("unknown MockConnection on this thread"))
    })
}

/// # Safety
/// `s` must be null or point to a null-terminated UTF-16 string.
unsafe fn read_string(s: *const u16) -> String {
    // SAFETY: guaranteed by the caller
    from_os_string(unsafe { get_str(s) })
}

/// # Safety
/// `source` and `description` must be null-terminated UTF-16 strings.
unsafe extern "system" fn mock_add_error(
    this: &Connection,
    code: c_ushort,
    source: *const u16,
    description: *const u16,
    scode: c_long,
) -> bool {
    // SAFETY: the caller passes null-terminated strings
    let (source, description) =
        unsafe { (read_string(source), read_string(description)) };
    with_connection_state(ptr::from_ref(this).addr(), |state| {
        state.errors.push(MockError {
            code,
            source,
            description,
            scode,
        });
    });
    true
}

extern "system" fn mock_read(
    _this: &Connection,
    _name: *mut u16,
    _value: &mut TVariant,
    _code: c_long,
    _description: *mut *mut u16,
) -> bool {
    false
}

extern "system" fn mock_write(
    _this: &Connection,
    _name: *mut u16,
    _value: &mut TVariant,
) -> bool {
    false
}

extern "system" fn mock_register_profile_as(
    _this: &Connection,
    _name: *mut u16,
) -> bool {
    false
}

extern "system" fn mock_set_event_buffer_depth(
    this: &Connection,
    depth: c_long,
) -> bool {
    with_connection_state(ptr::from_ref(this).addr(), |state| {
        state.event_buffer_depth = depth;
    });
    true
}

extern "system" fn mock_get_event_buffer_depth(this: &Connection) -> c_long {
    with_connection_state(ptr::from_ref(this).addr(), |state| {
        state.event_buffer_depth
    })
}

/// # Safety
/// All arguments must be null-terminated UTF-16 strings.
unsafe extern "system" fn mock_external_event(
    this: &Connection,
    caller: *mut u16,
    name: *mut u16,
    data: *mut u16,
) -> bool {
    // SAFETY: the caller passes null-terminated strings
    let event = unsafe {
        MockEvent {
            caller: read_string(caller),
            name: read_string(name),
            data: read_string(data),
        }
    };
    with_connection_state(ptr::from_ref(this).addr(), |state| {
        state.events.push(event);
    });
    true
}

extern "system" fn mock_clean_event_buffer(this: &Connection) {
    with_connection_state(ptr::from_ref(this).addr(), |state| {
        state.events.clear();
    });
}

extern "system" fn mock_set_status_line(
    _this: &Connection,
    _status: *mut u16,
) -> bool {
    false
}

extern "system" fn mock_reset_status_line(_this: &Connection) {}

static CONNECTION_VTABLE: ConnectionVTable = ConnectionVTable {
    dtor: 0,
    #[cfg(target_family = "unix")]
    dtor2: 0,
    add_error: mock_add_error,
    read: mock_read,
    write: mock_write,
    register_profile_as: mock_register_profile_as,
    set_event_buffer_depth: mock_set_event_buffer_depth,
    get_event_buffer_depth: mock_get_event_buffer_depth,
    external_event: mock_external_event,
    clean_event_buffer: mock_clean_event_buffer,
    set_status_line: mock_set_status_line,
    reset_status_line: mock_reset_status_line,
};

/// `IAddInDefBase` double recording errors, external events and the event
/// buffer depth
pub(crate) struct MockConnection {
    object: *mut Connection,
}

impl MockConnection {
    pub(crate) fn new() -> Self {
        let object = Box::into_raw(Box::new(Connection {
            vptr1: &CONNECTION_VTABLE,
        }));
        CONNECTION_STATES.with_borrow_mut(|states| {
            states.insert(object.addr(), ConnectionState::default())
        });
        Self { object }
    }

    /// The object to hand over to the library
    pub(crate) fn connection(&self) -> &Connection {
        // SAFETY: `object` comes from `Box::into_raw` and is freed only in
        // `Drop`, which cannot run while `self` is borrowed
        unsafe { &*self.object }
    }

    /// Recorded `AddError` calls
    pub(crate) fn errors(&self) -> Vec<MockError> {
        with_connection_state(self.object.addr(), |state| state.errors.clone())
    }

    /// Recorded `ExternalEvent` calls
    pub(crate) fn events(&self) -> Vec<MockEvent> {
        with_connection_state(self.object.addr(), |state| state.events.clone())
    }

    /// Depth last set through `SetEventBufferDepth`
    pub(crate) fn event_buffer_depth(&self) -> c_long {
        with_connection_state(self.object.addr(), |state| {
            state.event_buffer_depth
        })
    }
}

impl Drop for MockConnection {
    fn drop(&mut self) {
        CONNECTION_STATES
            .with_borrow_mut(|states| states.remove(&self.object.addr()));
        // SAFETY: `object` comes from `Box::into_raw` and is dropped once
        drop(unsafe { Box::from_raw(self.object) });
    }
}

/// Configuration of the property tests
pub(crate) fn proptest_config() -> ProptestConfig {
    if cfg!(miri) {
        // isolation forbids the failure persistence files, and the interpreter
        // is slow
        ProptestConfig {
            cases: 8,
            failure_persistence: None,
            ..ProptestConfig::default()
        }
    } else {
        ProptestConfig::default()
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::c_void;

    use super::{MockConnection, MockError, MockEvent, MockMemoryManager};
    use crate::ffi::connection::MessageCode;

    #[test]
    fn mock_memory_tracks_allocations() {
        let memory = MockMemoryManager::new();
        let Ok(blob) = memory.manager().alloc_blob(4) else {
            panic!("allocation failed");
        };
        assert_eq!(memory.live_allocations(), 1);
        assert_eq!(memory.alloc_count(), 1);
        assert_eq!(memory.free_count(), 0);

        let mut block = blob.as_ptr().cast::<c_void>();
        memory.manager().free_memory(&mut block);
        assert!(block.is_null());
        assert_eq!(memory.live_allocations(), 0);
        assert_eq!(memory.free_count(), 1);
    }

    #[test]
    fn mock_memory_failure_is_one_shot() {
        let memory = MockMemoryManager::new();
        memory.set_fail_next(true);
        assert!(memory.manager().alloc_blob(1).is_err());
        assert_eq!(memory.alloc_count(), 0);
        assert!(memory.manager().alloc_blob(1).is_ok());
        assert_eq!(memory.alloc_count(), 1);
    }

    #[test]
    #[should_panic(expected = "unknown or already freed pointer")]
    fn mock_memory_panics_on_unknown_pointer() {
        let memory = MockMemoryManager::new();
        let mut foreign = 0_u8;
        memory.state(|state| state.release(&raw mut foreign));
    }

    #[test]
    #[should_panic(expected = "unknown or already freed pointer")]
    fn mock_memory_panics_on_double_free() {
        let memory = MockMemoryManager::new();
        let Ok(blob) = memory.manager().alloc_blob(1) else {
            return;
        };
        memory.state(|state| {
            state.release(blob.as_ptr());
            state.release(blob.as_ptr());
        });
    }

    #[test]
    fn mock_connection_records_calls() {
        let mock = MockConnection::new();
        let connection = mock.connection();

        assert!(connection.add_error(MessageCode::Fail, "source", "описание"));
        assert!(connection.external_event("caller", "name", ""));
        assert!(connection.set_event_buffer_depth(42));

        assert_eq!(
            mock.errors(),
            vec![MockError {
                code: MessageCode::Fail as u16,
                source: "source".to_owned(),
                description: "описание".to_owned(),
                scode: 0,
            }]
        );
        assert_eq!(
            mock.events(),
            vec![MockEvent {
                caller: "caller".to_owned(),
                name: "name".to_owned(),
                data: String::new(),
            }]
        );
        assert_eq!(mock.event_buffer_depth(), 42);
        assert_eq!(connection.get_event_buffer_depth(), 42);
    }
}
