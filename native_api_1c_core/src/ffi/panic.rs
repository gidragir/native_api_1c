use std::panic::{AssertUnwindSafe, catch_unwind};

/// Runs `f`, returning `default` instead of letting a panic unwind into the
/// 1C platform. Every FFI entry point is meant to run its body through this.
pub(crate) fn catch_ffi<F: FnOnce() -> R, R>(default: R, f: F) -> R {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|payload| {
        // the payload's destructor is arbitrary code and may panic as well
        let dropped = catch_unwind(AssertUnwindSafe(move || drop(payload)));
        if let Err(nested) = dropped {
            // dropping this one could panic again, without end
            std::mem::forget(nested);
        }
        default
    })
}

#[cfg(test)]
mod tests {
    use std::{
        panic::panic_any,
        sync::atomic::{AtomicBool, Ordering},
    };

    use super::catch_ffi;

    #[test]
    fn test_catch_ffi_contains_panicking_payload_drop() {
        static DROPPED: AtomicBool = AtomicBool::new(false);
        // zero-sized, so forgetting the boxed nested payload leaks nothing
        struct Nested;
        struct PanicOnDrop;
        impl Drop for PanicOnDrop {
            fn drop(&mut self) {
                DROPPED.store(true, Ordering::Relaxed);
                panic_any(Nested);
            }
        }

        assert_eq!(catch_ffi(-1, || -> i32 { panic_any(PanicOnDrop) }), -1);
        assert!(DROPPED.load(Ordering::Relaxed));
    }

    #[test]
    fn test_catch_ffi_returns_closure_result() {
        assert_eq!(catch_ffi(0, || 42), 42);
    }

    #[test]
    fn test_catch_ffi_returns_default_on_panic() {
        assert_eq!(catch_ffi(-1, || -> i32 { panic!("boom") }), -1);
    }
}
