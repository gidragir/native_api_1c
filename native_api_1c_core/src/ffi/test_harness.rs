//! Test doubles for the objects provided by the 1C platform.
//!
//! The library receives only `&MemoryManager` and `&Connection`, whose
//! provenance covers a single vtable pointer. Mock state therefore lives in
//! thread-local registries keyed by the object address, not in trailing fields.

use std::{
    alloc::{Layout, alloc, dealloc},
    cell::{Cell, RefCell},
    collections::BTreeMap,
    ffi::{c_long, c_ulong, c_ushort, c_void},
    marker::PhantomData,
    ptr,
};

use proptest::prelude::ProptestConfig;

use super::{
    Component, This,
    connection::{Connection, ConnectionVTable},
    create_component, destroy_component,
    init_done::InitDoneBaseVTable,
    lang_extender::LanguageExtenderBaseVTable,
    locale_base::LocaleBaseVTable,
    memory_manager::{MemoryManager, MemoryManagerVTable},
    offset,
    provided_types::{TVariant, VariantType},
    string_utils::{from_os_string, get_str, os_string, os_string_nil},
    user_lang_base::UserLanguageBaseVTable,
};
use crate::interface::{
    AddInWrapper, AddInWrapperResult, ParamValue, ParamValues,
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
        // the platform may refuse an empty block, so the mock always does
        if size == 0 {
            return None;
        }
        let layout = Layout::from_size_align(size, BLOCK_ALIGN).ok()?;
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

/// `IMemoryManager` double backed by the Rust allocator. Refuses zero-sized
/// requests. Panics (aborting the test, as the call crosses an
/// `extern "system"` boundary) on a double free or on a pointer it did not
/// allocate.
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

/// Copies `s` into a string variant whose buffer belongs to `memory`, as the
/// platform passes string parameters
pub(crate) fn wstr_variant(memory: &MockMemoryManager, s: &str) -> TVariant {
    let mut variant = TVariant::default();
    let value = ParamValue::String(os_string(s));
    assert!(variant.update_from_return(memory.manager(), &value).is_ok());
    variant
}

/// Copies `data` into a blob variant whose buffer belongs to `memory`
pub(crate) fn blob_variant(
    memory: &MockMemoryManager,
    data: &[u8],
) -> TVariant {
    let mut variant = TVariant::default();
    let value = ParamValue::Blob(data.to_vec());
    assert!(variant.update_from_return(memory.manager(), &value).is_ok());
    variant
}

/// Frees the buffer of a string or blob variant, as the platform would
pub(crate) fn free_variant(memory: &MockMemoryManager, variant: &mut TVariant) {
    let mut buffer: *mut c_void = match variant.variant_type() {
        // SAFETY: `vt` marks `data_str` as the active field
        Some(VariantType::WStr) => unsafe { variant.value.data_str.ptr.cast() },
        // SAFETY: `vt` marks `data_blob` as the active field
        Some(VariantType::Blob) => unsafe {
            variant.value.data_blob.ptr.cast()
        },
        _ => return,
    };
    memory.manager().free_memory(&mut buffer);
    variant.vt = VariantType::Empty.into();
}

/// Frees a string the library allocated for the platform
pub(crate) fn free_wstr(memory: &MockMemoryManager, s: *const u16) -> String {
    // SAFETY: the library returns null-terminated strings
    let text = unsafe { read_string(s) };
    let mut buffer = s.cast_mut().cast::<c_void>();
    memory.manager().free_memory(&mut buffer);
    text
}

const TEST_PROP: &str = "Value";
const TEST_METHODS: [&str; 2] = ["Touch", "Swap"];

/// Add-in with one read-write property `Value` and two methods: `Touch`
/// (2 parameters, left untouched; as a function returns their count) and
/// `Swap` (1 parameter, overwritten with "out"; as a function returns "ret")
pub(crate) struct TestAddIn {
    pub(crate) name: Vec<u16>,
    pub(crate) value: ParamValue,
    /// Replaces the strings of `Swap` and the default value of its parameter
    pub(crate) reply: Option<ParamValue>,
    pub(crate) connection: Option<&'static Connection>,
    pub(crate) locale: Vec<u16>,
    pub(crate) language: Vec<u16>,
    pub(crate) done: bool,
    /// Calls that received an index no non-negative `c_long` converts to
    pub(crate) negative_indices: Cell<usize>,
}

impl TestAddIn {
    pub(crate) fn new() -> Self {
        Self {
            name: os_string_nil("TestAddIn"),
            value: ParamValue::String(os_string("hello")),
            reply: None,
            connection: None,
            locale: Vec::new(),
            language: Vec::new(),
            done: false,
            negative_indices: Cell::new(0),
        }
    }

    /// Counts the call if any index is a negative `c_long` cast to `usize`
    fn note(&self, indices: &[usize]) {
        let max = usize::try_from(c_long::MAX).unwrap_or(usize::MAX);
        if indices.iter().any(|&index| index > max) {
            self.negative_indices.set(self.negative_indices.get() + 1);
        }
    }
}

impl AddInWrapper for TestAddIn {
    fn init(&mut self, interface: &'static Connection) -> bool {
        self.connection = Some(interface);
        true
    }

    fn done(&mut self) {
        self.done = true;
    }

    fn register_extension_as(&mut self) -> &[u16] {
        &self.name
    }

    fn get_n_props(&self) -> usize {
        1
    }

    fn find_prop(&self, name: &[u16]) -> Option<usize> {
        (name == os_string_nil(TEST_PROP)).then_some(0)
    }

    fn get_prop_name(&self, num: usize, alias: usize) -> Option<Vec<u16>> {
        self.note(&[num, alias]);
        (num == 0 && alias <= 1).then(|| os_string_nil(TEST_PROP))
    }

    fn get_prop_val(&self, num: usize) -> AddInWrapperResult<ParamValue> {
        self.note(&[num]);
        if num == 0 {
            Ok(self.value.clone())
        } else {
            Err(())
        }
    }

    fn set_prop_val(
        &mut self,
        num: usize,
        val: ParamValue,
    ) -> AddInWrapperResult<()> {
        self.note(&[num]);
        if num != 0 {
            return Err(());
        }
        self.value = val;
        Ok(())
    }

    fn is_prop_readable(&self, num: usize) -> bool {
        self.note(&[num]);
        num == 0
    }

    fn is_prop_writable(&self, num: usize) -> bool {
        self.note(&[num]);
        num == 0
    }

    fn get_n_methods(&self) -> usize {
        TEST_METHODS.len()
    }

    fn find_method(&self, name: &[u16]) -> Option<usize> {
        TEST_METHODS
            .iter()
            .position(|method| name == os_string_nil(method))
    }

    fn get_method_name(&self, num: usize, alias: usize) -> Option<Vec<u16>> {
        self.note(&[num, alias]);
        let method = TEST_METHODS.get(num)?;
        (alias <= 1).then(|| os_string_nil(method))
    }

    fn get_n_params(&self, num: usize) -> usize {
        self.note(&[num]);
        match num {
            0 => 2,
            1 => 1,
            _ => 0,
        }
    }

    fn get_param_def_value(
        &self,
        method_num: usize,
        param_num: usize,
    ) -> Option<ParamValue> {
        self.note(&[method_num, param_num]);
        (method_num == 1 && param_num == 0)
            .then(|| self.reply.clone().unwrap_or(ParamValue::I32(7)))
    }

    fn has_ret_val(&self, method_num: usize) -> bool {
        self.note(&[method_num]);
        method_num == 1
    }

    fn call_as_proc(
        &mut self,
        method_num: usize,
        params: &mut ParamValues,
    ) -> AddInWrapperResult<()> {
        self.note(&[method_num]);
        match method_num {
            0 => Ok(()),
            1 if !params.is_empty() => {
                params[0] = self
                    .reply
                    .clone()
                    .unwrap_or_else(|| ParamValue::String(os_string("out")));
                Ok(())
            }
            _ => Err(()),
        }
    }

    fn call_as_func(
        &mut self,
        method_num: usize,
        params: &mut ParamValues,
    ) -> AddInWrapperResult<ParamValue> {
        self.note(&[method_num]);
        match method_num {
            0 => i32::try_from(params.len())
                .map(ParamValue::I32)
                .map_err(drop),
            1 => {
                self.call_as_proc(1, params)?;
                Ok(self
                    .reply
                    .clone()
                    .unwrap_or_else(|| ParamValue::String(os_string("ret"))))
            }
            _ => Err(()),
        }
    }

    fn set_locale(&mut self, loc: &[u16]) {
        self.locale = loc.to_vec();
    }

    fn set_user_interface_language_code(&mut self, lang: &[u16]) {
        self.language = lang.to_vec();
    }
}

/// Add-in panicking in every method
pub(crate) struct PanickingAddIn;

impl AddInWrapper for PanickingAddIn {
    fn init(&mut self, _interface: &'static Connection) -> bool {
        panic!("init")
    }

    fn get_info(&self) -> u16 {
        panic!("get_info")
    }

    fn done(&mut self) {
        panic!("done")
    }

    fn register_extension_as(&mut self) -> &[u16] {
        panic!("register_extension_as")
    }

    fn get_n_props(&self) -> usize {
        panic!("get_n_props")
    }

    fn find_prop(&self, _name: &[u16]) -> Option<usize> {
        panic!("find_prop")
    }

    fn get_prop_name(&self, _num: usize, _alias: usize) -> Option<Vec<u16>> {
        panic!("get_prop_name")
    }

    fn get_prop_val(&self, _num: usize) -> AddInWrapperResult<ParamValue> {
        panic!("get_prop_val")
    }

    fn set_prop_val(
        &mut self,
        _num: usize,
        _val: ParamValue,
    ) -> AddInWrapperResult<()> {
        panic!("set_prop_val")
    }

    fn is_prop_readable(&self, _num: usize) -> bool {
        panic!("is_prop_readable")
    }

    fn is_prop_writable(&self, _num: usize) -> bool {
        panic!("is_prop_writable")
    }

    fn get_n_methods(&self) -> usize {
        panic!("get_n_methods")
    }

    fn find_method(&self, _name: &[u16]) -> Option<usize> {
        panic!("find_method")
    }

    fn get_method_name(&self, _num: usize, _alias: usize) -> Option<Vec<u16>> {
        panic!("get_method_name")
    }

    fn get_n_params(&self, _num: usize) -> usize {
        panic!("get_n_params")
    }

    fn get_param_def_value(
        &self,
        _method_num: usize,
        _param_num: usize,
    ) -> Option<ParamValue> {
        panic!("get_param_def_value")
    }

    fn has_ret_val(&self, _method_num: usize) -> bool {
        panic!("has_ret_val")
    }

    fn call_as_proc(
        &mut self,
        _method_num: usize,
        _params: &mut ParamValues,
    ) -> AddInWrapperResult<()> {
        panic!("call_as_proc")
    }

    fn call_as_func(
        &mut self,
        _method_num: usize,
        _params: &mut ParamValues,
    ) -> AddInWrapperResult<ParamValue> {
        panic!("call_as_func")
    }

    fn set_locale(&mut self, _loc: &[u16]) {
        panic!("set_locale")
    }

    fn set_user_interface_language_code(&mut self, _lang: &[u16]) {
        panic!("set_user_interface_language_code")
    }
}

/// Add-in whose `Drop` panics; its methods are never called
pub(crate) struct DropPanickingAddIn {
    pub(crate) payload: Vec<u8>,
}

impl Drop for DropPanickingAddIn {
    fn drop(&mut self) {
        panic!("DropPanickingAddIn::drop")
    }
}

impl AddInWrapper for DropPanickingAddIn {
    fn init(&mut self, _interface: &'static Connection) -> bool {
        false
    }

    fn done(&mut self) {}

    fn register_extension_as(&mut self) -> &[u16] {
        &[]
    }

    fn get_n_props(&self) -> usize {
        0
    }

    fn find_prop(&self, _name: &[u16]) -> Option<usize> {
        None
    }

    fn get_prop_name(&self, _num: usize, _alias: usize) -> Option<Vec<u16>> {
        None
    }

    fn get_prop_val(&self, _num: usize) -> AddInWrapperResult<ParamValue> {
        Err(())
    }

    fn set_prop_val(
        &mut self,
        _num: usize,
        _val: ParamValue,
    ) -> AddInWrapperResult<()> {
        Err(())
    }

    fn is_prop_readable(&self, _num: usize) -> bool {
        false
    }

    fn is_prop_writable(&self, _num: usize) -> bool {
        false
    }

    fn get_n_methods(&self) -> usize {
        0
    }

    fn find_method(&self, _name: &[u16]) -> Option<usize> {
        None
    }

    fn get_method_name(&self, _num: usize, _alias: usize) -> Option<Vec<u16>> {
        None
    }

    fn get_n_params(&self, _num: usize) -> usize {
        0
    }

    fn get_param_def_value(
        &self,
        _method_num: usize,
        _param_num: usize,
    ) -> Option<ParamValue> {
        None
    }

    fn has_ret_val(&self, _method_num: usize) -> bool {
        false
    }

    fn call_as_proc(
        &mut self,
        _method_num: usize,
        _params: &mut ParamValues,
    ) -> AddInWrapperResult<()> {
        Err(())
    }

    fn call_as_func(
        &mut self,
        _method_num: usize,
        _params: &mut ParamValues,
    ) -> AddInWrapperResult<ParamValue> {
        Err(())
    }

    fn set_locale(&mut self, _loc: &[u16]) {}

    fn set_user_interface_language_code(&mut self, _lang: &[u16]) {}
}

/// Component made by `create_component`, driven through its vtables the way
/// the platform does. Destroyed on drop unless already destroyed.
pub(crate) struct RawComponent<T: AddInWrapper + 'static> {
    pub(crate) ptr: *mut c_void,
    addin: PhantomData<T>,
}

impl<T: AddInWrapper + 'static> RawComponent<T> {
    pub(crate) fn new(addin: T) -> Self {
        let mut ptr = ptr::null_mut();
        // SAFETY: `ptr` is a writable out-pointer
        assert_eq!(unsafe { create_component(&mut ptr, addin) }, 1);
        assert!(!ptr.is_null());
        Self {
            ptr,
            addin: PhantomData,
        }
    }

    /// Interface pointer of base class `slot` and its vtable
    fn interface<V: 'static>(&self, slot: usize) -> (*mut c_void, &'static V) {
        assert!(!self.ptr.is_null(), "component already destroyed");
        // SAFETY: the component starts with four vtable references
        let interface = unsafe { self.ptr.cast::<&'static V>().add(slot) };
        // SAFETY: `interface` points to an initialised vtable reference
        (interface.cast(), unsafe { interface.read() })
    }

    pub(super) fn init_done(
        &self,
    ) -> (
        *mut This<{ offset::INIT_DONE }, T>,
        &'static InitDoneBaseVTable<T>,
    ) {
        let (this, vtable) = self.interface(offset::INIT_DONE);
        (this.cast(), vtable)
    }

    pub(super) fn lang_extender(
        &self,
    ) -> (
        *mut This<{ offset::LANG_EXTENDER }, T>,
        &'static LanguageExtenderBaseVTable<T>,
    ) {
        let (this, vtable) = self.interface(offset::LANG_EXTENDER);
        (this.cast(), vtable)
    }

    pub(super) fn locale(
        &self,
    ) -> (
        *mut This<{ offset::LOCALE }, T>,
        &'static LocaleBaseVTable<T>,
    ) {
        let (this, vtable) = self.interface(offset::LOCALE);
        (this.cast(), vtable)
    }

    pub(super) fn user_lang(
        &self,
    ) -> (
        *mut This<{ offset::USER_LANG }, T>,
        &'static UserLanguageBaseVTable<T>,
    ) {
        let (this, vtable) = self.interface(offset::USER_LANG);
        (this.cast(), vtable)
    }

    /// The add-in inside the component; do not hold it across vtable calls
    pub(crate) fn addin(&self) -> &T {
        assert!(!self.ptr.is_null(), "component already destroyed");
        // SAFETY: `ptr` points to a live component that no vtable call is
        // currently borrowing
        unsafe { &(*self.ptr.cast::<Component<T>>()).addin }
    }

    /// Calls `destroy_component` as `DestroyObject` does
    pub(crate) fn destroy(&mut self) -> c_long {
        // SAFETY: `ptr` is null or a component made by `create_component`
        unsafe { destroy_component(&mut self.ptr) }
    }
}

impl<T: AddInWrapper + 'static> Drop for RawComponent<T> {
    fn drop(&mut self) {
        if !self.ptr.is_null() {
            self.destroy();
        }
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
