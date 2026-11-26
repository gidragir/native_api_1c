use std::{
    ffi::{c_int, c_void},
    mem::offset_of,
    ptr,
    slice::from_raw_parts,
};

use chrono::{Datelike, Timelike};

use crate::interface::ParamValue;

use super::memory_manager::{AllocationError, MemoryManager};

/// Type representing 1C date and time values
/// # Fields
/// * `sec` - seconds after the minute - [0, 60] including leap second
/// * `min` - minutes after the hour - [0, 59]
/// * `hour` - hours since midnight - [0, 23]
/// * `mday` - day of the month - [1, 31]
/// * `mon` - month of the year - [0, 11]
/// * `year` - years since 1900
/// * `wday` - days since Sunday - [0, 6]
/// * `yday` - days since January 1 - [0, 365]
/// * `isdst` - daylight savings time flag
/// * `gmtoff` - seconds east of UTC (unix only)
/// * `zone` - timezone abbreviation (unix only), never dereferenced by this
///   library and null in values received from the platform
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Tm {
    pub sec: c_int,
    pub min: c_int,
    pub hour: c_int,
    pub mday: c_int,
    pub mon: c_int,
    pub year: c_int,
    pub wday: c_int,
    pub yday: c_int,
    pub isdst: c_int,

    #[cfg(target_family = "unix")]
    pub gmtoff: std::ffi::c_long,
    #[cfg(target_family = "unix")]
    pub zone: *const std::ffi::c_char,
}

// SAFETY: the only non-`Send` field is `zone`, which this library never
// dereferences; it is nulled in values read from the platform. Dereferencing it
// requires `unsafe` code that has to justify the access itself.
#[cfg(target_family = "unix")]
unsafe impl Send for Tm {}

// SAFETY: shared access only reads the pointer value, see `Send` above
#[cfg(target_family = "unix")]
unsafe impl Sync for Tm {}

impl From<&Tm> for chrono::NaiveDateTime {
    /// Values that do not form a valid date and time are converted to the Unix
    /// epoch
    fn from(value: &Tm) -> Self {
        let date = value
            .year
            .checked_add(1900)
            .zip(value.mon.checked_add(1))
            .and_then(|(year, month)| {
                chrono::NaiveDate::from_ymd_opt(
                    year,
                    u32::try_from(month).ok()?,
                    u32::try_from(value.mday).ok()?,
                )
            });

        date.and_then(|date| {
            date.and_hms_opt(
                u32::try_from(value.hour).ok()?,
                u32::try_from(value.min).ok()?,
                u32::try_from(value.sec).ok()?,
            )
        })
        .unwrap_or_else(|| chrono::DateTime::UNIX_EPOCH.naive_utc())
    }
}

impl From<Tm> for chrono::NaiveDateTime {
    fn from(value: Tm) -> Self {
        Self::from(&value)
    }
}

impl From<&chrono::NaiveDateTime> for Tm {
    fn from(value: &chrono::NaiveDateTime) -> Self {
        Self {
            sec: value.time().second() as c_int,
            min: value.time().minute() as c_int,
            hour: value.time().hour() as c_int,
            mday: value.date().day() as c_int,
            mon: value.date().month0() as c_int,
            year: value.date().year() as c_int - 1900,
            wday: value.date().weekday().num_days_from_sunday() as c_int,
            yday: value.ordinal0() as c_int,
            isdst: 0,
            #[cfg(target_family = "unix")]
            gmtoff: 0,
            #[cfg(target_family = "unix")]
            zone: ptr::null(),
        }
    }
}

impl From<chrono::NaiveDateTime> for Tm {
    fn from(value: chrono::NaiveDateTime) -> Self {
        Self::from(&value)
    }
}

#[cfg(target_family = "unix")]
impl PartialEq for Tm {
    fn eq(&self, other: &Self) -> bool {
        self.sec == other.sec
            && self.min == other.min
            && self.hour == other.hour
            && self.mday == other.mday
            && self.mon == other.mon
            && self.year == other.year
            && self.wday == other.wday
            && self.yday == other.yday
            && self.isdst == other.isdst
            && self.gmtoff == other.gmtoff
            && self.zone == other.zone
    }
}

#[cfg(target_family = "windows")]
impl PartialEq for Tm {
    fn eq(&self, other: &Self) -> bool {
        self.sec == other.sec
            && self.min == other.min
            && self.hour == other.hour
            && self.mday == other.mday
            && self.mon == other.mon
            && self.year == other.year
            && self.wday == other.wday
            && self.yday == other.yday
            && self.isdst == other.isdst
    }
}

/// Type representing 1C variant values
/// # Fields
/// `mem` - pointer to the MemoryManager object
/// `variant` - pointer to the TVariant object
/// `result` - pointer to the result of the operation
pub struct ReturnValue<'a> {
    pub mem: &'a MemoryManager,
    pub variant: &'a mut TVariant,
    pub result: &'a mut bool,
}

#[allow(dead_code)]
impl<'a> ReturnValue<'a> {
    /// Creates a new ReturnValue object
    pub fn new(
        mem: &'a MemoryManager,
        variant: &'a mut TVariant,
        result: &'a mut bool,
    ) -> Self {
        Self {
            mem,
            variant,
            result,
        }
    }

    /// Sets the value of the ReturnValue object to empty. A string or blob
    /// buffer the variant held before is not released
    pub fn set_empty(self) {
        self.variant.vt = VariantType::Empty.into();
    }

    /// Sets the value of the ReturnValue object to integer `i32`. A string or
    /// blob buffer the variant held before is not released
    pub fn set_i32(self, val: i32) {
        self.variant.vt = VariantType::Int32.into();
        self.variant.value.i32 = val;
    }

    /// Sets the value of the ReturnValue object to bool `bool`. A string or
    /// blob buffer the variant held before is not released
    pub fn set_bool(self, val: bool) {
        self.variant.vt = VariantType::Bool.into();
        self.variant.value.bool = val;
    }

    /// Sets the value of the ReturnValue object to float `f64`. A string or
    /// blob buffer the variant held before is not released
    pub fn set_f64(self, val: f64) {
        self.variant.vt = VariantType::Double.into();
        self.variant.value.f64 = val;
    }

    /// Sets the value of the ReturnValue object to date-time `Tm`. A string or
    /// blob buffer the variant held before is not released
    pub fn set_date(self, val: Tm) {
        self.variant.vt = VariantType::Time.into();
        self.variant.value.tm = val;
    }

    /// Sets the value of the ReturnValue object to UTF-16 `&[u16]`. A string or
    /// blob buffer the variant held before is not released. If the length does
    /// not fit in `u32` or the allocation fails, `result` is set to `false` and
    /// the variant is left unchanged; otherwise `result` is not written
    pub fn set_str(self, val: &[u16]) {
        let Ok(len) = buffer_len(val.len()) else {
            *self.result = false;
            return;
        };
        let Ok(ptr) = self.mem.alloc_str(val.len()) else {
            *self.result = false;
            return;
        };

        // SAFETY: `ptr` is a fresh platform block with room for `val.len()`
        // elements, so it cannot overlap `val`
        unsafe {
            ptr::copy_nonoverlapping(val.as_ptr(), ptr.as_ptr(), val.len())
        };

        self.variant.vt = VariantType::WStr.into();
        self.variant.value.data_str.ptr = ptr.as_ptr();
        self.variant.value.data_str.len = len;
    }

    /// Sets the value of the ReturnValue object to blob `&[u8]`. A string or
    /// blob buffer the variant held before is not released. If the length does
    /// not fit in `u32` or the allocation fails, `result` is set to `false` and
    /// the variant is left unchanged; otherwise `result` is not written
    pub fn set_blob(self, val: &[u8]) {
        let Ok(len) = buffer_len(val.len()) else {
            *self.result = false;
            return;
        };
        let Ok(ptr) = self.mem.alloc_blob(val.len()) else {
            *self.result = false;
            return;
        };

        // SAFETY: `ptr` is a fresh platform block with room for `val.len()`
        // elements, so it cannot overlap `val`
        unsafe {
            ptr::copy_nonoverlapping(val.as_ptr(), ptr.as_ptr(), val.len())
        };

        self.variant.vt = VariantType::Blob.into();
        self.variant.value.data_blob.ptr = ptr.as_ptr();
        self.variant.value.data_blob.len = len;
    }
}

/// Length of a string or blob buffer as stored in `tVariant`; lengths that
/// do not fit are reported as an allocation failure instead of truncated
fn buffer_len(len: usize) -> Result<u32, AllocationError> {
    u32::try_from(len).map_err(|_| AllocationError)
}

/// Copies a string or blob buffer received from the platform. Returns `None`
/// if the buffer is null although its length is not zero.
/// # Safety
/// A non-null `ptr` must be valid for reads of `len` elements, unless `len` is
/// zero.
unsafe fn copy_buffer<E: Copy>(ptr: *const E, len: u32) -> Option<Vec<E>> {
    if len == 0 {
        return Some(Vec::new());
    }
    if ptr.is_null() {
        return None;
    }
    // SAFETY: `ptr` is non-null, hence valid for `len` elements per the caller
    Some(unsafe { from_raw_parts(ptr, len as usize) }.to_vec())
}

impl<'a> From<&'a TVariant> for ParamValue {
    /// Unknown and unsupported variant types are converted to
    /// [`ParamValue::Empty`], as are strings and blobs with a null pointer and
    /// a non-zero length
    fn from(param: &'a TVariant) -> ParamValue {
        let Some(variant_type) = param.variant_type() else {
            return Self::Empty;
        };

        match variant_type {
            // the platform may store any non-zero byte as true, which is not
            // a valid Rust `bool`, so the byte is read as `u8`
            VariantType::Bool => {
                let byte = ptr::from_ref(&param.value).cast::<u8>();
                // SAFETY: `VariantValue` is `repr(C)`, so its `bool` field
                // starts at offset 0; `vt` marks it as the active field, hence
                // the platform initialised the byte behind `byte`
                Self::Bool(unsafe { byte.read() } != 0)
            }
            // SAFETY: `vt` marks `i32` as the active field
            VariantType::Int32 => Self::I32(unsafe { param.value.i32 }),
            // SAFETY: `vt` marks `f64` as the active field
            VariantType::Double => Self::F64(unsafe { param.value.f64 }),
            VariantType::Time => {
                // SAFETY: `vt` marks `tm` as the active field
                let tm = unsafe { param.value.tm };
                // the platform's pointer must not outlive the call
                #[cfg(target_family = "unix")]
                let tm = Tm {
                    zone: ptr::null(),
                    ..tm
                };
                Self::Date(tm)
            }
            VariantType::WStr => {
                // SAFETY: `vt` marks `data_str` as the active field
                let data = unsafe { param.value.data_str };
                // SAFETY: the platform provides `len` units behind a non-null
                // pointer
                unsafe { copy_buffer(data.ptr, data.len) }
                    .map_or(Self::Empty, Self::String)
            }
            VariantType::Blob => {
                // SAFETY: `vt` marks `data_blob` as the active field
                let data = unsafe { param.value.data_blob };
                // SAFETY: the platform provides `len` bytes behind a non-null
                // pointer
                unsafe { copy_buffer(data.ptr, data.len) }
                    .map_or(Self::Empty, Self::Blob)
            }
            _ => Self::Empty,
        }
    }
}

/// Variant types known to the Native API, see [`RawVariantType`] for the
/// representation used in [`TVariant`]
#[repr(u16)]
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VariantType {
    Empty = 0,
    Null,
    Int16,     //int16_t
    Int32,     //int32_t
    Float,     //float
    Double,    //double
    Date,      //DATE (double)
    Time,      //struct tm
    PStr,      //struct str    string
    Interface, //struct iface
    Error,     //int32_t errCode
    Bool,      //bool
    Variant,   //struct _tVariant *
    Int8,      //int8_t
    UInt8,     //uint8_t
    UInt16,    //uint16_t
    UInt32,    //uint32_t
    Int64,     //int64_t
    UInt64,    //uint64_t
    Int,       //int   Depends on architecture
    UInt,      //unsigned int  Depends on architecture
    HResult,   //long hRes
    WStr,      //struct wstr
    Blob,      //means in struct str binary data contain
    ClsID,     //UUID

    Undefined = 0xFFFF,
}

impl TryFrom<u16> for VariantType {
    /// The unknown discriminant
    type Error = u16;

    fn try_from(value: u16) -> Result<Self, u16> {
        Ok(match value {
            0 => Self::Empty,
            1 => Self::Null,
            2 => Self::Int16,
            3 => Self::Int32,
            4 => Self::Float,
            5 => Self::Double,
            6 => Self::Date,
            7 => Self::Time,
            8 => Self::PStr,
            9 => Self::Interface,
            10 => Self::Error,
            11 => Self::Bool,
            12 => Self::Variant,
            13 => Self::Int8,
            14 => Self::UInt8,
            15 => Self::UInt16,
            16 => Self::UInt32,
            17 => Self::Int64,
            18 => Self::UInt64,
            19 => Self::Int,
            20 => Self::UInt,
            21 => Self::HResult,
            22 => Self::WStr,
            23 => Self::Blob,
            24 => Self::ClsID,
            0xFFFF => Self::Undefined,
            unknown => return Err(unknown),
        })
    }
}

/// Variant type discriminant exactly as stored by the platform. Any value is
/// valid here, including ones missing from [`VariantType`].
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RawVariantType(pub u16);

impl From<VariantType> for RawVariantType {
    fn from(value: VariantType) -> Self {
        Self(value as u16)
    }
}

/// Type representing stored String data
/// # Fields
/// * `ptr` - pointer to the data
/// * `len` - length of the data
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataStr {
    pub ptr: *mut u16,
    pub len: u32,
}

/// Type representing stored Blob data
/// # Fields
/// * `ptr` - pointer to the data
/// * `len` - length of the data
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataBlob {
    pub ptr: *mut u8,
    pub len: u32,
}

/// Type encapsulating 1C variant values
/// # Fields
/// * `bool` - boolean value
/// * `i32` - integer value
/// * `f64` - float value
/// * `tm` - date-time value
/// * `data_str` - UTF-16 string value
/// * `data_blob` - blob value
#[repr(C)]
pub union VariantValue {
    pub bool: bool,
    pub i32: i32,
    pub f64: f64,
    pub tm: Tm,
    pub data_str: DataStr,
    pub data_blob: DataBlob,
}

/// Type encapsulating 1C variant values for internal use
#[repr(C)]
pub struct TVariant {
    pub value: VariantValue,
    pub elements: u32, //Dimension for an one-dimensional array in pvarVal
    pub vt: RawVariantType,
}

impl Default for TVariant {
    fn default() -> Self {
        Self {
            value: VariantValue { bool: false },
            elements: 0,
            vt: VariantType::Empty.into(),
        }
    }
}

impl TVariant {
    /// Type of the stored value, `None` if the discriminant is unknown
    pub fn variant_type(&self) -> Option<VariantType> {
        VariantType::try_from(self.vt.0).ok()
    }

    /// Buffer owned by a string or blob variant, null for any other type
    fn owned_buffer(&self) -> *mut c_void {
        match self.variant_type() {
            Some(VariantType::WStr) => {
                // SAFETY: `vt` marks `data_str` as the active field
                let data = unsafe { self.value.data_str };
                data.ptr.cast()
            }
            Some(VariantType::Blob) => {
                // SAFETY: `vt` marks `data_blob` as the active field
                let data = unsafe { self.value.data_blob };
                data.ptr.cast()
            }
            _ => ptr::null_mut(),
        }
    }

    /// Replaces the value with a copy of `v`, releasing the previously owned
    /// string or blob. On error the variant is left unchanged.
    /// # Safety
    /// If `vt` is `WStr` or `Blob`, the stored pointer must be null or a live
    /// block of `mem_mngr` that nothing else frees or uses afterwards.
    pub unsafe fn update_to_str(
        &mut self,
        mem_mngr: &MemoryManager,
        v: &[u16],
    ) -> Result<u32, AllocationError> {
        let len = buffer_len(v.len())?;
        let mut old_buffer = self.owned_buffer();

        let ptr = mem_mngr.alloc_str(v.len())?;
        // SAFETY: `ptr` is a fresh platform block with room for `v.len()`
        // units, so it cannot overlap `v`
        unsafe {
            ptr::copy_nonoverlapping(v.as_ptr(), ptr.as_ptr(), v.len());
        }

        self.value.data_str = DataStr {
            ptr: ptr.as_ptr(),
            len,
        };
        self.vt = VariantType::WStr.into();

        if !old_buffer.is_null() {
            mem_mngr.free_memory(&mut old_buffer);
        }

        Ok(len)
    }

    /// Replaces the value with a copy of `v`, releasing the previously owned
    /// string or blob. On error the variant is left unchanged.
    /// # Safety
    /// If `vt` is `WStr` or `Blob`, the stored pointer must be null or a live
    /// block of `mem_mngr` that nothing else frees or uses afterwards.
    pub unsafe fn update_to_blob(
        &mut self,
        mem_mngr: &MemoryManager,
        v: &[u8],
    ) -> Result<u32, AllocationError> {
        let len = buffer_len(v.len())?;
        let mut old_buffer = self.owned_buffer();

        let ptr = mem_mngr.alloc_blob(v.len())?;
        // SAFETY: `ptr` is a fresh platform block with room for `v.len()`
        // bytes, so it cannot overlap `v`
        unsafe {
            ptr::copy_nonoverlapping(v.as_ptr(), ptr.as_ptr(), v.len());
        }

        self.value.data_blob = DataBlob {
            ptr: ptr.as_ptr(),
            len,
        };
        self.vt = VariantType::Blob.into();

        if !old_buffer.is_null() {
            mem_mngr.free_memory(&mut old_buffer);
        }

        Ok(len)
    }

    /// Replaces the value with a boolean. Unlike
    /// [`TVariant::update_from_return`], does not release a string or
    /// blob buffer the variant held before
    pub fn update_to_bool(&mut self, v: bool) {
        self.value.bool = v;
        self.vt = VariantType::Bool.into();
    }

    /// Replaces the value with an integer. Unlike
    /// [`TVariant::update_from_return`], does not release a string or
    /// blob buffer the variant held before
    pub fn update_to_i32(&mut self, v: i32) {
        self.value.i32 = v;
        self.vt = VariantType::Int32.into();
    }

    /// Replaces the value with a float. Unlike
    /// [`TVariant::update_from_return`], does not release a string or
    /// blob buffer the variant held before
    pub fn update_to_f64(&mut self, v: f64) {
        self.value.f64 = v;
        self.vt = VariantType::Double.into();
    }

    /// Replaces the value with a date-time. Unlike
    /// [`TVariant::update_from_return`], does not release a string or
    /// blob buffer the variant held before
    pub fn update_to_date(&mut self, v: Tm) {
        self.value.tm = v;
        self.vt = VariantType::Time.into();
    }

    /// Stores a value returned by the add-in, releasing the previously owned
    /// string or blob. Strings and blobs are copied into platform memory; if
    /// that allocation fails, the variant is left unchanged. The variant must
    /// satisfy the ownership contract of [`TVariant::update_to_str`].
    pub fn update_from_return(
        &mut self,
        mem_mngr: &MemoryManager,
        value: &ParamValue,
    ) -> Result<(), AllocationError> {
        // must be read before `vt` changes; strings and blobs release it
        // themselves, once the new buffer is allocated
        let mut old_buffer = self.owned_buffer();

        match value {
            ParamValue::Empty => self.vt = VariantType::Empty.into(),
            ParamValue::Bool(v) => self.update_to_bool(*v),
            ParamValue::I32(v) => self.update_to_i32(*v),
            ParamValue::F64(v) => self.update_to_f64(*v),
            ParamValue::Date(v) => self.update_to_date(*v),
            ParamValue::String(v) => {
                // SAFETY: a buffer held by the variant comes from the platform
                // or from a previous update with its memory manager
                unsafe { self.update_to_str(mem_mngr, v) }?;
                return Ok(());
            }
            ParamValue::Blob(v) => {
                // SAFETY: a buffer held by the variant comes from the platform
                // or from a previous update with its memory manager
                unsafe { self.update_to_blob(mem_mngr, v) }?;
                return Ok(());
            }
        }

        if !old_buffer.is_null() {
            mem_mngr.free_memory(&mut old_buffer);
        }
        Ok(())
    }
}

// layouts of the C++ `struct tm` and `tVariant`, checked at compile time on
// every target
#[cfg(all(target_family = "unix", target_pointer_width = "64"))]
const _: () = {
    assert!(size_of::<Tm>() == 56);
    assert!(offset_of!(Tm, gmtoff) == 40);
    assert!(offset_of!(Tm, zone) == 48);
    assert!(size_of::<TVariant>() == 64);
    assert!(align_of::<TVariant>() == 8);
    assert!(offset_of!(TVariant, elements) == 56);
    assert!(offset_of!(TVariant, vt) == 60);
};

#[cfg(target_family = "windows")]
const _: () = {
    assert!(size_of::<Tm>() == 36);
    assert!(size_of::<TVariant>() == 48);
    assert!(align_of::<TVariant>() == 8);
    assert!(offset_of!(TVariant, elements) == 40);
    assert!(offset_of!(TVariant, vt) == 44);
};

const _: () = {
    assert!(offset_of!(TVariant, value) == 0);
    assert!(size_of::<RawVariantType>() == size_of::<u16>());
    assert!(size_of::<VariantType>() == size_of::<u16>());
};

#[cfg(test)]
mod tests {
    use std::{
        ffi::{c_int, c_void},
        ptr,
    };

    use chrono::{DateTime, NaiveDateTime};
    use proptest::{collection::vec, prelude::*};

    use super::{
        DataBlob, DataStr, RawVariantType, ReturnValue, TVariant, Tm,
        VariantType, VariantValue, buffer_len,
    };
    use crate::{
        ffi::{
            memory_manager::{AllocationError, MemoryManager},
            test_harness::{MockMemoryManager, proptest_config},
        },
        interface::ParamValue,
    };

    /// Pointer nobody allocated
    fn garbage<E>() -> *mut E {
        ptr::without_provenance_mut(0x1000)
    }

    fn str_variant(ptr: *mut u16, len: u32) -> TVariant {
        TVariant {
            value: VariantValue {
                data_str: DataStr { ptr, len },
            },
            elements: 0,
            vt: VariantType::WStr.into(),
        }
    }

    fn blob_variant(ptr: *mut u8, len: u32) -> TVariant {
        TVariant {
            value: VariantValue {
                data_blob: DataBlob { ptr, len },
            },
            elements: 0,
            vt: VariantType::Blob.into(),
        }
    }

    /// Variant with the given discriminant whose union holds garbage
    fn variant_with_garbage(vt: RawVariantType) -> TVariant {
        TVariant {
            vt,
            ..str_variant(garbage(), 7)
        }
    }

    /// Frees the buffer of a string or blob variant, as the platform would
    fn free_owned_buffer(memory: &MemoryManager, variant: &mut TVariant) {
        let mut buffer: *mut c_void = match variant.variant_type() {
            Some(VariantType::WStr) => {
                // SAFETY: `vt` marks `data_str` as the active field
                let data = unsafe { variant.value.data_str };
                data.ptr.cast()
            }
            Some(VariantType::Blob) => {
                // SAFETY: `vt` marks `data_blob` as the active field
                let data = unsafe { variant.value.data_blob };
                data.ptr.cast()
            }
            _ => return,
        };
        memory.free_memory(&mut buffer);
        variant.vt = VariantType::Empty.into();
    }

    #[test]
    fn test_tm_layout_and_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Tm>();
        assert_send_sync::<ParamValue>();

        #[cfg(target_family = "unix")]
        {
            assert!(size_of::<Tm>() >= 56);
            assert!(Tm::default().zone.is_null());
            let epoch = DateTime::UNIX_EPOCH.naive_utc();
            assert!(Tm::from(epoch).zone.is_null());
        }
    }

    #[test]
    #[cfg(target_family = "unix")]
    fn test_tvariant_date_drops_foreign_zone_pointer() {
        let variant = TVariant {
            value: VariantValue {
                tm: Tm {
                    mday: 1,
                    zone: garbage(),
                    ..Tm::default()
                },
            },
            elements: 0,
            vt: VariantType::Time.into(),
        };

        let ParamValue::Date(tm) = ParamValue::from(&variant) else {
            panic!("date expected");
        };
        assert_eq!(tm.mday, 1);
        assert!(tm.zone.is_null());
    }

    #[test]
    fn test_tm_out_of_range_converts_to_unix_epoch() {
        let valid = Tm {
            year: 100,
            mday: 1,
            ..Tm::default()
        };
        let extremes = [
            Tm {
                year: c_int::MAX,
                ..valid
            },
            Tm {
                year: c_int::MIN,
                ..valid
            },
            Tm {
                mon: c_int::MAX,
                ..valid
            },
            Tm { mon: -1, ..valid },
            Tm {
                mday: c_int::MIN,
                ..valid
            },
            Tm { hour: -1, ..valid },
            Tm {
                min: c_int::MAX,
                ..valid
            },
            Tm { sec: -1, ..valid },
            Tm::default(),
        ];

        for tm in extremes {
            assert_eq!(
                NaiveDateTime::from(tm),
                DateTime::UNIX_EPOCH.naive_utc(),
                "{tm:?}"
            );
        }
    }

    #[test]
    fn test_variant_type_try_from_matches_discriminants() {
        let known: Vec<u16> = (0..=u16::MAX)
            .filter(|raw| match VariantType::try_from(*raw) {
                Ok(variant_type) => {
                    assert_eq!(
                        RawVariantType::from(variant_type),
                        RawVariantType(*raw)
                    );
                    true
                }
                Err(unknown) => {
                    assert_eq!(unknown, *raw);
                    false
                }
            })
            .collect();

        let expected: Vec<u16> = (0..=24).chain([0xFFFF]).collect();
        assert_eq!(known, expected);
    }

    #[test]
    fn test_tvariant_unknown_discriminant_no_ub() {
        let variant = variant_with_garbage(RawVariantType(0x1234));

        assert_eq!(variant.variant_type(), None);
        assert_eq!(ParamValue::from(&variant), ParamValue::Empty);
    }

    #[test]
    fn test_tvariant_null_and_empty_str_blob() {
        for ptr in [ptr::null_mut(), garbage()] {
            assert_eq!(
                ParamValue::from(&str_variant(ptr, 0)),
                ParamValue::String(Vec::new())
            );
        }
        for ptr in [ptr::null_mut(), garbage()] {
            assert_eq!(
                ParamValue::from(&blob_variant(ptr, 0)),
                ParamValue::Blob(Vec::new())
            );
        }
        assert_eq!(
            ParamValue::from(&str_variant(ptr::null_mut(), 5)),
            ParamValue::Empty
        );
        assert_eq!(
            ParamValue::from(&blob_variant(ptr::null_mut(), 5)),
            ParamValue::Empty
        );
    }

    #[test]
    fn test_tvariant_bool_accepts_any_platform_byte() {
        for (byte, expected) in [(0, false), (1, true), (2, true), (255, true)]
        {
            // the first byte of the union is the one read as `bool`
            let variant = TVariant {
                value: VariantValue {
                    i32: i32::from_ne_bytes([byte, 0, 0, 0]),
                },
                elements: 0,
                vt: VariantType::Bool.into(),
            };
            assert_eq!(ParamValue::from(&variant), ParamValue::Bool(expected));
        }
    }

    #[test]
    fn test_buffer_len_rejects_lengths_beyond_u32() {
        let max = usize::try_from(u32::MAX).unwrap();
        assert_eq!(buffer_len(0), Ok(0));
        assert_eq!(buffer_len(max), Ok(u32::MAX));
        #[cfg(target_pointer_width = "64")]
        assert_eq!(buffer_len(max + 1), Err(AllocationError));
    }

    #[test]
    fn test_update_to_str_on_empty_variant_does_not_free_garbage() {
        for vt in [VariantType::Empty.into(), RawVariantType(0x1234)] {
            let memory = MockMemoryManager::new();
            let mut variant = variant_with_garbage(vt);

            // SAFETY: the variant does not own any buffer
            let result =
                unsafe { variant.update_to_str(memory.manager(), &[1, 2, 3]) };
            assert_eq!(result, Ok(3));
            assert_eq!(memory.alloc_count(), 1);
            assert_eq!(memory.free_count(), 0);

            // SAFETY: the variant owns the buffer allocated by `memory`
            let result =
                unsafe { variant.update_to_str(memory.manager(), &[4]) };
            assert_eq!(result, Ok(1));
            assert_eq!(memory.alloc_count(), 2);
            assert_eq!(memory.free_count(), 1);
            assert_eq!(memory.live_allocations(), 1);
            assert_eq!(ParamValue::from(&variant), ParamValue::String(vec![4]));
        }
    }

    #[test]
    fn test_update_to_blob_on_number_variant_does_not_free_garbage() {
        let memory = MockMemoryManager::new();
        let mut variant = variant_with_garbage(VariantType::Int32.into());

        // SAFETY: the variant does not own any buffer
        let result =
            unsafe { variant.update_to_blob(memory.manager(), &[1, 2, 3]) };
        assert_eq!(result, Ok(3));
        assert_eq!(memory.requested_sizes(), vec![3]);
        assert_eq!(memory.free_count(), 0);

        // SAFETY: the variant owns the buffer allocated by `memory`
        let result = unsafe { variant.update_to_blob(memory.manager(), &[4]) };
        assert_eq!(result, Ok(1));
        assert_eq!(memory.free_count(), 1);
        assert_eq!(memory.live_allocations(), 1);
        assert_eq!(ParamValue::from(&variant), ParamValue::Blob(vec![4]));
    }

    #[test]
    fn test_update_does_not_free_null_buffer() {
        let memory = MockMemoryManager::new();
        let mut string = str_variant(ptr::null_mut(), 0);
        let mut blob = blob_variant(ptr::null_mut(), 0);

        // SAFETY: neither variant owns a buffer
        unsafe {
            assert_eq!(string.update_to_blob(memory.manager(), &[1]), Ok(1));
            assert_eq!(blob.update_to_str(memory.manager(), &[1]), Ok(1));
        }
        assert_eq!(memory.free_count(), 0);
        assert_eq!(memory.live_allocations(), 2);
    }

    #[test]
    fn test_update_with_empty_slice() {
        let memory = MockMemoryManager::new();
        let mut variant = TVariant::default();

        // SAFETY: the variant owns no buffer, then the one from `memory`
        unsafe {
            assert_eq!(variant.update_to_str(memory.manager(), &[]), Ok(0));
            assert_eq!(
                ParamValue::from(&variant),
                ParamValue::String(Vec::new())
            );
            assert_eq!(variant.update_to_blob(memory.manager(), &[]), Ok(0));
        }
        assert_eq!(ParamValue::from(&variant), ParamValue::Blob(Vec::new()));
        assert_eq!(memory.live_allocations(), 1);

        free_owned_buffer(memory.manager(), &mut variant);
        assert_eq!(memory.live_allocations(), 0);
    }

    #[test]
    fn test_update_from_return_propagates_oom() {
        let memory = MockMemoryManager::new();
        let mut variant = TVariant::default();
        let buffers = [ParamValue::String(vec![1]), ParamValue::Blob(vec![1])];

        for value in &buffers {
            memory.set_fail_next(true);
            assert_eq!(
                variant.update_from_return(memory.manager(), value),
                Err(AllocationError)
            );
            assert_eq!(variant.variant_type(), Some(VariantType::Empty));
        }

        // a failed replacement keeps the owned buffer intact
        let kept = ParamValue::String(vec![2]);
        assert_eq!(variant.update_from_return(memory.manager(), &kept), Ok(()));
        for value in &buffers {
            memory.set_fail_next(true);
            assert_eq!(
                variant.update_from_return(memory.manager(), value),
                Err(AllocationError)
            );
            assert_eq!(ParamValue::from(&variant), kept);
        }
        assert_eq!(memory.free_count(), 0);

        free_owned_buffer(memory.manager(), &mut variant);
        assert_eq!(memory.live_allocations(), 0);
    }

    fn scalar_values() -> [ParamValue; 5] {
        [
            ParamValue::Empty,
            ParamValue::Bool(true),
            ParamValue::I32(1),
            ParamValue::F64(1.5),
            ParamValue::Date(Tm::default()),
        ]
    }

    #[test]
    fn test_update_from_return_releases_buffer_replaced_by_scalar() {
        for buffer in [ParamValue::String(vec![1]), ParamValue::Blob(vec![1])] {
            for scalar in scalar_values() {
                let memory = MockMemoryManager::new();
                let mut variant = TVariant::default();
                assert_eq!(
                    variant.update_from_return(memory.manager(), &buffer),
                    Ok(())
                );
                assert_eq!(memory.live_allocations(), 1);

                assert_eq!(
                    variant.update_from_return(memory.manager(), &scalar),
                    Ok(())
                );
                assert_eq!(ParamValue::from(&variant), scalar);
                assert_eq!(memory.free_count(), 1);
                assert_eq!(memory.live_allocations(), 0);
            }
        }
    }

    #[test]
    fn test_update_from_return_scalar_frees_only_owned_buffers() {
        let memory = MockMemoryManager::new();
        for scalar in scalar_values() {
            let variants = [
                variant_with_garbage(VariantType::Empty.into()),
                variant_with_garbage(VariantType::Int32.into()),
                variant_with_garbage(RawVariantType(0x1234)),
                str_variant(ptr::null_mut(), 0),
                blob_variant(ptr::null_mut(), 0),
            ];
            for mut variant in variants {
                assert_eq!(
                    variant.update_from_return(memory.manager(), &scalar),
                    Ok(())
                );
                assert_eq!(ParamValue::from(&variant), scalar);
            }
        }
        assert_eq!(memory.free_count(), 0);
    }

    #[test]
    fn test_return_value_setters() {
        let memory = MockMemoryManager::new();
        let mut variant = TVariant::default();
        let mut result = true;
        macro_rules! check {
            ($setter:ident($($arg:expr)?), $expected:expr) => {
                ReturnValue::new(memory.manager(), &mut variant, &mut result)
                    .$setter($($arg)?);
                assert_eq!(ParamValue::from(&variant), $expected);
                free_owned_buffer(memory.manager(), &mut variant);
            };
        }

        check!(set_empty(), ParamValue::Empty);
        check!(set_i32(1), ParamValue::I32(1));
        check!(set_bool(true), ParamValue::Bool(true));
        check!(set_f64(1.5), ParamValue::F64(1.5));
        check!(set_date(Tm::default()), ParamValue::Date(Tm::default()));
        check!(set_str(&[1, 2]), ParamValue::String(vec![1, 2]));
        check!(set_blob(&[3]), ParamValue::Blob(vec![3]));
        check!(set_str(&[]), ParamValue::String(Vec::new()));
        check!(set_blob(&[]), ParamValue::Blob(Vec::new()));
        assert!(result);
        assert_eq!(memory.live_allocations(), 0);

        memory.set_fail_next(true);
        check!(set_str(&[1]), ParamValue::Empty);
        assert!(!result);

        result = true;
        memory.set_fail_next(true);
        check!(set_blob(&[1]), ParamValue::Empty);
        assert!(!result);
    }

    /// Mostly meaningful values mixed with arbitrary ones
    fn tm_field() -> impl Strategy<Value = c_int> {
        prop_oneof![any::<c_int>(), -2..400]
    }

    fn any_tm() -> impl Strategy<Value = Tm> {
        [
            tm_field(),
            tm_field(),
            tm_field(),
            tm_field(),
            tm_field(),
            tm_field(),
            tm_field(),
            tm_field(),
            tm_field(),
        ]
        .prop_map(
            |[sec, min, hour, mday, mon, year, wday, yday, isdst]| Tm {
                sec,
                min,
                hour,
                mday,
                mon,
                year,
                wday,
                yday,
                isdst,
                #[cfg(target_family = "unix")]
                gmtoff: wday.into(),
                #[cfg(target_family = "unix")]
                zone: ptr::null(),
            },
        )
    }

    fn any_buffer_value() -> impl Strategy<Value = ParamValue> {
        prop_oneof![
            vec(any::<u16>(), 0..64).prop_map(ParamValue::String),
            vec(any::<u8>(), 0..64).prop_map(ParamValue::Blob),
        ]
    }

    fn any_param_value() -> impl Strategy<Value = ParamValue> {
        prop_oneof![
            Just(ParamValue::Empty),
            any::<bool>().prop_map(ParamValue::Bool),
            any::<i32>().prop_map(ParamValue::I32),
            any::<f64>()
                .prop_filter("NaN never equals itself", |v| !v.is_nan())
                .prop_map(ParamValue::F64),
            any_tm().prop_map(ParamValue::Date),
            any_buffer_value(),
        ]
    }

    proptest! {
        #![proptest_config(proptest_config())]

        #[test]
        fn prop_tm_to_naive_date_time_never_panics(tm in any_tm()) {
            let date = NaiveDateTime::from(&tm);
            prop_assert_eq!(NaiveDateTime::from(Tm::from(date)), date);
        }

        #[test]
        fn prop_naive_date_time_round_trips_through_tm(
            date in (-8_000_000_000_000_i64..8_000_000_000_000)
                .prop_filter_map("out of chrono range", |secs| {
                    DateTime::from_timestamp(secs, 0).map(|d| d.naive_utc())
                }),
        ) {
            prop_assert_eq!(NaiveDateTime::from(Tm::from(date)), date);
        }

        #[test]
        fn prop_param_value_round_trips_through_tvariant(
            value in any_param_value(),
        ) {
            let memory = MockMemoryManager::new();
            let mut variant = TVariant::default();

            prop_assert_eq!(
                variant.update_from_return(memory.manager(), &value),
                Ok(())
            );
            prop_assert_eq!(ParamValue::from(&variant), value);

            free_owned_buffer(memory.manager(), &mut variant);
            prop_assert_eq!(memory.live_allocations(), 0);
        }

        #[test]
        fn prop_successive_updates_do_not_leak(
            values in vec(any_param_value(), 1..8),
        ) {
            let memory = MockMemoryManager::new();
            let mut variant = TVariant::default();

            for value in &values {
                prop_assert_eq!(
                    variant.update_from_return(memory.manager(), value),
                    Ok(())
                );
                prop_assert_eq!(&ParamValue::from(&variant), value);
                let owns_buffer = matches!(
                    value,
                    ParamValue::String(_) | ParamValue::Blob(_)
                );
                prop_assert_eq!(
                    memory.live_allocations(),
                    usize::from(owns_buffer)
                );
            }

            free_owned_buffer(memory.manager(), &mut variant);
            prop_assert_eq!(memory.live_allocations(), 0);
        }
    }
}
