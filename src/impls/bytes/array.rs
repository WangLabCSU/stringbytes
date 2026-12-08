use std::borrow::Cow;

use crate::impls::impl_as_bytes;
use crate::{Sealed, Token};

impl_as_bytes!(
    /// Exposes all bytes of the array.
    ///
    /// Converting the array itself into a [`Vec<u8>`] or [`String`] copies its
    /// bytes. [`Box<[u8; N]>`](Box) reuses its allocation for
    /// [`into_bytes`](crate::AsBytes::into_bytes); [`Rc`](std::rc::Rc) and
    /// [`Arc`](std::sync::Arc) copy the stored array's bytes.
    ///
    /// Checked and lossy string conversions validate UTF-8.
    [const N: usize]; [u8; N] {
        /// Returns the entire array as a byte slice.
        #[inline]
        fn as_bytes(&self) -> &[u8] {
            self
        }
    }
);

// Rc and Arc store the array alongside reference counts, so their allocations
// cannot back a Vec. try_unwrap can move all N bytes to a stack temporary before
// copying them into the result, adding a copy and risking stack overflow for
// large N. Keep the copying defaults to copy directly from the array in place.
impl<const N: usize> Sealed for [u8; N] {
    /// Converts the boxed array into a vector, reusing its allocation.
    #[inline]
    fn box_into_bytes(self: Box<Self>, _: Token) -> Vec<u8> {
        // Coercing to Box<[u8]> preserves the allocation's layout, so
        // into_vec can take it over without moving the array onto the stack.
        <[u8]>::into_vec(self)
    }
}

/// Copies the array into an owned byte buffer.
impl<const N: usize> crate::IntoCow for [u8; N] {
    type Borrowed = [u8];

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, [u8]>
    where
        Self: 'a,
    {
        Cow::Owned(self.to_vec())
    }
}

/// Borrows the referenced contents without copying.
impl<const N: usize> crate::IntoCow for &[u8; N] {
    type Borrowed = [u8];

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(self)
    }
}

/// Borrows the referenced contents without copying.
impl<const N: usize> crate::IntoCow for &mut [u8; N] {
    type Borrowed = [u8];

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(self)
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::rc::Rc;
    use std::sync::Arc;
    use std::thread;

    use crate::{AsBytes, IntoCow};

    // Native stack regressions need an array larger than the 64 KiB worker
    // stack. Under Miri, smaller inputs suffice to check the same conversions.
    const LARGE_ARRAY_LEN: usize = if cfg!(miri) { 32 } else { 128 * 1024 };

    #[test]
    fn as_bytes_array_exposes_stable_contents() {
        for input in [
            *b"text",
            *b"\0e\xcc\x81",
            *b"ok\xff\0",
            *b"ok\xe2\x82",
            *b"\xc0\x80\0\0",
            *b"\xed\xa0\x80\0",
        ] {
            let storage = input;
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_array_matches_as_ref() {
        for input in [
            *b"text",
            *b"\0e\xcc\x81",
            *b"ok\xff\0",
            *b"ok\xe2\x82",
            *b"\xc0\x80\0\0",
            *b"\xed\xa0\x80\0",
        ] {
            let storage = input;
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsRef::<[u8]>::as_ref(&storage);
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_array_reflects_as_mut_edits() {
        let input = *b"text";
        let mut storage = input;
        let address = AsBytes::as_bytes(&storage).as_ptr();
        {
            let bytes = AsMut::<[u8]>::as_mut(&mut storage);
            assert_eq!(bytes, b"text");
            assert_eq!(bytes.as_ptr(), address);
            bytes[0] = b'n';
        }
        assert_eq!(AsBytes::as_bytes(&storage), b"next");
        assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
    }

    #[test]
    fn to_bytes_array_returns_an_independent_copy() {
        for input in [
            *b"text",
            *b"\0e\xcc\x81",
            *b"ok\xff\0",
            *b"ok\xe2\x82",
            *b"\xc0\x80\0\0",
            *b"\xed\xa0\x80\0",
        ] {
            let storage = input;
            let mut bytes = AsBytes::to_bytes(&storage);
            assert_eq!(bytes, input);
            if !bytes.is_empty() {
                assert_ne!(bytes.as_ptr(), AsBytes::as_bytes(&storage).as_ptr());
                bytes[0] ^= 0xff;
            }
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn into_bytes_array_copies_storage() {
        for input in [
            *b"text",
            *b"\0e\xcc\x81",
            *b"ok\xff\0",
            *b"ok\xe2\x82",
            *b"\xc0\x80\0\0",
            *b"\xed\xa0\x80\0",
        ] {
            let storage = input;
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let bytes = AsBytes::into_bytes(storage);
            assert_eq!(bytes, input);
            if !input.is_empty() {
                assert_ne!(bytes.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_bytes_empty_array() {
        let storage: [u8; 0] = [];
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"");
    }

    #[test]
    fn into_cow_shared_reference_borrows_contents() {
        let source = *b"a\xff";
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, [u8]> = IntoCow::into_cow(&source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_mutable_reference_borrows_contents() {
        let mut source = *b"a\xff";
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, [u8]> = IntoCow::into_cow(&mut source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_array_owns_bytes() {
        let value: Cow<'_, [u8]> = IntoCow::into_cow(*b"a\xff");
        assert!(matches!(value, Cow::Owned(_)));
        assert_eq!(value.as_ref(), b"a\xff");
    }

    #[test]
    fn into_cow_empty_array() {
        let value: Cow<'_, [u8]> = IntoCow::into_cow([]);
        assert!(matches!(value, Cow::Owned(_)));
        assert!(value.is_empty());
    }

    #[test]
    fn try_borrow_str_array_borrows_valid_utf8() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let storage = input;
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_borrow_str_array_reports_invalid_utf8() {
        for (input, valid_up_to, error_len) in [
            (*b"ok\xff\0", 2, Some(1)),
            (*b"ok\xe2\x82", 2, None),
            (*b"\xc0\x80\0\0", 0, Some(1)),
            (*b"\xed\xa0\x80\0", 0, Some(1)),
        ] {
            let storage = input;
            let error = AsBytes::try_borrow_str(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_to_string_array_copies_valid_utf8() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let storage = input;
            let mut value = AsBytes::try_to_string(&storage).unwrap();
            assert_eq!(value, expected);
            if !value.is_empty() {
                assert_ne!(value.as_ptr(), AsBytes::as_bytes(&storage).as_ptr());
            }
            value.make_ascii_uppercase();
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_to_string_array_reports_invalid_utf8_without_changing_storage() {
        for (input, valid_up_to, error_len) in [
            (*b"ok\xff\0", 2, Some(1)),
            (*b"ok\xe2\x82", 2, None),
            (*b"\xc0\x80\0\0", 0, Some(1)),
            (*b"\xed\xa0\x80\0", 0, Some(1)),
        ] {
            let storage = input;
            let error = AsBytes::try_to_string(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn to_string_lossy_array_borrows_valid_utf8() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let storage = input;
            let value = AsBytes::to_string_lossy(&storage);
            assert!(matches!(value, Cow::Borrowed(_)));
            assert_eq!(value, expected);
            // Empty buffers may borrow the standard library's static empty string.
            if !value.is_empty() {
                assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
            }
        }
    }

    #[test]
    fn to_string_lossy_array_owns_replacement_text() {
        for (input, expected) in [
            (*b"ok\xff\0", "ok�\0"),
            (*b"ok\xe2\x82", "ok�"),
            (*b"\xc0\x80\0\0", "��\0\0"),
            (*b"\xed\xa0\x80\0", "���\0"),
        ] {
            let storage = input;
            let value = AsBytes::to_string_lossy(&storage);
            assert!(matches!(value, Cow::Owned(_)));
            assert_eq!(value, expected);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_into_string_array_copies_storage() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let storage = input;
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::try_into_string(storage).unwrap();
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_array_error_returns_original() {
        for (input, valid_up_to, error_len) in [
            (*b"ok\xff\0", 2, Some(1)),
            (*b"ok\xe2\x82", 2, None),
            (*b"\xc0\x80\0\0", 0, Some(1)),
            (*b"\xed\xa0\x80\0", 0, Some(1)),
        ] {
            let storage = input;
            let error = AsBytes::try_into_string(storage).unwrap_err();
            assert_eq!(error.utf8_error().valid_up_to(), valid_up_to);
            assert_eq!(error.utf8_error().error_len(), error_len);
            let bytes = error.into_inner();
            assert_eq!(AsBytes::as_bytes(&bytes), &input[..]);
        }
    }

    #[test]
    fn try_into_string_empty_array() {
        let storage: [u8; 0] = [];
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "");
    }

    #[test]
    fn into_string_lossy_array_valid_utf8_copies_storage() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let storage = input;
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_string_lossy_array_replaces_invalid_utf8() {
        for (input, expected) in [
            (*b"ok\xff\0", "ok�\0"),
            (*b"ok\xe2\x82", "ok�"),
            (*b"\xc0\x80\0\0", "��\0\0"),
            (*b"\xed\xa0\x80\0", "���\0"),
        ] {
            let storage = input;
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
        }
    }

    #[test]
    fn into_string_lossy_empty_array() {
        let storage: [u8; 0] = [];
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "");
    }

    #[test]
    fn box_into_bytes_array_reuses_allocation() {
        let storage = Box::new(*b"text");
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = 4;
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn box_into_bytes_empty_array_has_no_allocation() {
        let storage = Box::new([0_u8; 0]);
        let capacity = 0;
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"");
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn rc_into_bytes_large_array_on_small_stack() {
        // Allocate on the heap before entering the small worker stack.
        let storage: Box<[u8; LARGE_ARRAY_LEN]> = vec![0xff; LARGE_ARRAY_LEN]
            .into_boxed_slice()
            .try_into()
            .unwrap();
        let value = thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || {
                let storage: Rc<[u8; LARGE_ARRAY_LEN]> = Rc::from(storage);
                AsBytes::into_bytes(storage)
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(value, vec![0xff; LARGE_ARRAY_LEN]);
    }

    #[test]
    fn arc_into_bytes_large_array_on_small_stack() {
        // Allocate on the heap before entering the small worker stack.
        let storage: Box<[u8; LARGE_ARRAY_LEN]> = vec![0xff; LARGE_ARRAY_LEN]
            .into_boxed_slice()
            .try_into()
            .unwrap();
        let value = thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || {
                let storage: Arc<[u8; LARGE_ARRAY_LEN]> = Arc::from(storage);
                AsBytes::into_bytes(storage)
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(value, vec![0xff; LARGE_ARRAY_LEN]);
    }

    #[test]
    fn box_into_string_array_reuses_allocation() {
        let storage = Box::new(*b"text");
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = 4;
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn box_into_string_array_error_keeps_allocation() {
        let storage = Box::new(*b"ok\xff");
        let address = AsBytes::as_bytes(&storage).as_ptr();

        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn box_into_string_empty_array_has_no_allocation() {
        let storage = Box::new([0_u8; 0]);
        let capacity = 0;
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "");
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn rc_into_string_large_array_on_small_stack() {
        // Allocate on the heap before entering the small worker stack.
        let storage: Box<[u8; LARGE_ARRAY_LEN]> = vec![b'a'; LARGE_ARRAY_LEN]
            .into_boxed_slice()
            .try_into()
            .unwrap();
        let value = thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || {
                let storage: Rc<[u8; LARGE_ARRAY_LEN]> = Rc::from(storage);
                AsBytes::try_into_string(storage).unwrap()
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(value, "a".repeat(LARGE_ARRAY_LEN));
    }

    #[test]
    fn rc_into_string_array_returns_original_on_error() {
        let storage: Rc<[u8; 3]> = Rc::new(*b"ok\xff");
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        assert_eq!(AsBytes::as_bytes(&error.into_inner()), b"ok\xff");
    }

    #[test]
    fn arc_into_string_large_array_on_small_stack() {
        // Allocate on the heap before entering the small worker stack.
        let storage: Box<[u8; LARGE_ARRAY_LEN]> = vec![b'a'; LARGE_ARRAY_LEN]
            .into_boxed_slice()
            .try_into()
            .unwrap();
        let value = thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || {
                let storage: Arc<[u8; LARGE_ARRAY_LEN]> = Arc::from(storage);
                AsBytes::try_into_string(storage).unwrap()
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(value, "a".repeat(LARGE_ARRAY_LEN));
    }

    #[test]
    fn arc_into_string_array_returns_original_on_error() {
        let storage: Arc<[u8; 3]> = Arc::new(*b"ok\xff");
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        assert_eq!(AsBytes::as_bytes(&error.into_inner()), b"ok\xff");
    }

    #[test]
    fn borrow_array_exposes_same_slice() {
        let source = *b"a\xff";
        let borrowed: &[u8] = std::borrow::Borrow::borrow(&source);
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
        assert_eq!(AsBytes::as_bytes(borrowed), b"a\xff");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&source),
            AsBytes::as_bytes(borrowed)
        ));
    }

    #[test]
    fn to_owned_array_preserves_contents() {
        let source = *b"a\xff";
        let owned: [u8; 2] = ToOwned::to_owned(&source);
        assert_eq!(AsBytes::as_bytes(&owned), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }

    #[test]
    fn clone_into_array_replaces_contents() {
        let source = *b"a\xff";
        let mut target: [u8; 2] = *b"zz";
        ToOwned::clone_into(&source, &mut target);
        assert_eq!(AsBytes::as_bytes(&target), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }

    #[test]
    fn into_std_cow_array_reference_preserves_borrowed_bytes() {
        let source = *b"a\xff";
        let bytes = AsBytes::as_bytes(&source);
        assert_eq!(bytes, b"a\xff");
        let value: std::borrow::Cow<'_, [u8]> = (&source).into();
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(&value), b"a\xff");
        assert!(std::ptr::eq(AsBytes::as_bytes(&value), bytes));
    }
}
