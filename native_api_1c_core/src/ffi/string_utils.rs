use std::slice::from_raw_parts;

/// Helper function to convert pointer to UTF-16 string to Rust slice
/// # Arguments
/// * `s` - pointer to null-terminated UTF-16 string, may be null
/// # Returns
/// `&[u16]` - slice of UTF-16 characters including the null terminator, empty
/// if `s` is null
/// # Safety
/// A non-null `s` must point to a null-terminated UTF-16 string that stays
/// valid and unmodified for the lifetime `'a`
pub unsafe fn get_str<'a>(s: *const u16) -> &'a [u16] {
    if s.is_null() {
        return &[];
    }

    let mut len = 0;
    // SAFETY: `s` is non-null and every unit up to and including the
    // terminator is readable
    while unsafe { *s.add(len) } != 0 {
        len += 1;
    }

    // SAFETY: `len + 1` units, ending with the terminator, were just read
    unsafe { from_raw_parts(s, len + 1) }
}

/// Helper function to convert Rust string to UTF-16 string
/// # Arguments
/// * `s` - Rust string
/// # Returns
/// `Vec<u16>` - UTF-16 string with null terminator
pub fn os_string_nil(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Helper function to convert Rust string to UTF-16 string
/// # Arguments
/// * `s` - Rust string
/// # Returns
/// `Vec<u16>` - UTF-16 string without null terminator
#[cfg(target_family = "unix")]
pub fn os_string(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// Helper function to convert Rust string to UTF-16 string
/// # Arguments
/// * `s` - Rust string
/// # Returns
/// `Vec<u16>` - UTF-16 string with null terminator
#[cfg(target_family = "windows")]
pub fn os_string(s: &str) -> Vec<u16> {
    let os_str = std::ffi::OsStr::new(s);
    std::os::windows::prelude::OsStrExt::encode_wide(os_str).collect()
}

/// Helper function to convert UTF-16 string to Rust string
/// # Arguments
/// * `s` - UTF-16 string
/// # Returns
/// `String` - Rust string
pub fn from_os_string(s: &[u16]) -> String {
    String::from_utf16_lossy(s)
        .trim_end_matches(char::from(0))
        .to_string()
}

#[cfg(test)]
mod tests {
    use std::ptr;

    use proptest::{collection::vec, prelude::*};

    use super::{from_os_string, get_str, os_string_nil};
    use crate::ffi::test_harness::proptest_config;

    proptest! {
        #![proptest_config(proptest_config())]

        #[test]
        fn prop_os_string_nil_round_trips(chars in vec(any::<char>(), 0..64)) {
            let s: String = chars.into_iter().collect();
            let encoded = os_string_nil(&s);
            prop_assert_eq!(encoded.last(), Some(&0));
            // embedded nulls survive, trailing ones merge with the terminator
            prop_assert_eq!(from_os_string(&encoded), s.trim_end_matches('\0'));
        }

        #[test]
        fn prop_os_string_nil_is_readable_by_get_str(
            chars in vec(
                any::<char>().prop_filter("no nulls", |c| *c != '\0'),
                0..64,
            ),
        ) {
            let s: String = chars.into_iter().collect();
            let encoded = os_string_nil(&s);
            // SAFETY: `encoded` is null-terminated and outlives `read`
            let read = unsafe { get_str(encoded.as_ptr()) };
            prop_assert_eq!(read, encoded.as_slice());
            prop_assert_eq!(from_os_string(read), s);
        }

        #[test]
        fn prop_from_os_string_accepts_any_units(
            units in vec(any::<u16>(), 0..64),
        ) {
            prop_assert!(!from_os_string(&units).ends_with('\0'));
        }
    }

    #[test]
    fn test_os_string_nil_always_null_terminated() {
        assert_eq!(os_string_nil("abc"), vec![97_u16, 98, 99, 0]);
        assert_eq!(os_string_nil(""), vec![0_u16]);
    }

    #[test]
    fn test_get_str_null_is_empty() {
        // SAFETY: null is explicitly allowed
        let s = unsafe { get_str(ptr::null()) };
        assert_eq!(s, &[] as &[u16]);
    }

    #[test]
    fn test_get_str_includes_terminator() {
        let buffer = [49_u16, 67, 0, 99];
        // SAFETY: `buffer` contains a terminator and outlives the slice
        let s = unsafe { get_str(buffer.as_ptr()) };
        assert_eq!(s, &buffer[..3]);
    }
}
