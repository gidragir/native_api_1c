use std::panic::{AssertUnwindSafe, catch_unwind};

/// Runs `f`, returning `default` instead of letting a panic unwind into the
/// 1C platform. Every FFI entry point is meant to run its body through this.
pub(crate) fn catch_ffi<F: FnOnce() -> R, R>(default: R, f: F) -> R {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::catch_ffi;

    #[test]
    fn test_catch_ffi_returns_closure_result() {
        assert_eq!(catch_ffi(0, || 42), 42);
    }

    #[test]
    fn test_catch_ffi_returns_default_on_panic() {
        assert_eq!(catch_ffi(-1, || -> i32 { panic!("boom") }), -1);
    }
}
