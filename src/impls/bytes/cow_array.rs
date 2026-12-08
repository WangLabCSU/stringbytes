use std::borrow::Cow;

use crate::impls::impl_as_bytes;
use crate::Sealed;

impl_as_bytes!(
    /// Exposes the bytes of the borrowed or owned array.
    ///
    /// Both variants copy when an owned result is needed, including through
    /// [`Box`], [`Rc`](std::rc::Rc), and [`Arc`](std::sync::Arc). The owned
    /// array is stored inline and has no separate buffer to transfer.
    ///
    /// Checked and lossy string conversions validate UTF-8.
    [const N: usize]; Cow<'_, [u8; N]> {
        /// Borrows the bytes of the borrowed or owned array.
        #[inline]
        fn as_bytes(&self) -> &[u8] {
            self.as_ref()
        }
    }
);

// Cow::Owned stores the array inline; Cow::Borrowed owns no buffer. Neither can
// transfer an allocation to Vec, even through Box, Rc, or Arc. The sized-pointer
// helpers can move the enum onto the stack before copying its bytes. This can
// require space for the entire owned array even when the variant is Borrowed.
// Keep the copying defaults to read the current view in place, avoiding extra
// moves and stack overflow for large N.
impl<const N: usize> Sealed for Cow<'_, [u8; N]> {}

/// Borrows a borrowed array as a slice, or copies an owned array into a vector.
impl<const N: usize> crate::IntoCow for Cow<'_, [u8; N]> {
    type Borrowed = [u8];

    /// Borrows an existing slice or copies an owned array into a vector.
    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, [u8]>
    where
        Self: 'a,
    {
        match self {
            Cow::Borrowed(value) => Cow::Borrowed(value),
            Cow::Owned(value) => Cow::Owned(value.to_vec()),
        }
    }
}

/// Borrows the referenced contents without copying.
impl<const N: usize> crate::IntoCow for &Cow<'_, [u8; N]> {
    type Borrowed = [u8];

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(Cow::as_ref(self))
    }
}

/// Borrows the referenced contents without copying.
impl<const N: usize> crate::IntoCow for &mut Cow<'_, [u8; N]> {
    type Borrowed = [u8];

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(Cow::as_ref(self))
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
    fn as_bytes_cow_array_borrowed_exposes_stable_contents() {
        for input in [
            *b"text",
            *b"\0e\xcc\x81",
            *b"ok\xff\0",
            *b"ok\xe2\x82",
            *b"\xc0\x80\0\0",
            *b"\xed\xa0\x80\0",
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_cow_array_borrowed_matches_deref() {
        for input in [
            *b"text",
            *b"\0e\xcc\x81",
            *b"ok\xff\0",
            *b"ok\xe2\x82",
            *b"\xc0\x80\0\0",
            *b"\xed\xa0\x80\0",
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_cow_array_owned_exposes_stable_contents() {
        for input in [
            *b"text",
            *b"\0e\xcc\x81",
            *b"ok\xff\0",
            *b"ok\xe2\x82",
            *b"\xc0\x80\0\0",
            *b"\xed\xa0\x80\0",
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_cow_array_owned_matches_deref() {
        for input in [
            *b"text",
            *b"\0e\xcc\x81",
            *b"ok\xff\0",
            *b"ok\xe2\x82",
            *b"\xc0\x80\0\0",
            *b"\xed\xa0\x80\0",
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn to_bytes_cow_array_borrowed_returns_an_independent_copy() {
        for input in [
            *b"text",
            *b"\0e\xcc\x81",
            *b"ok\xff\0",
            *b"ok\xe2\x82",
            *b"\xc0\x80\0\0",
            *b"\xed\xa0\x80\0",
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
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
    fn to_bytes_cow_array_owned_returns_an_independent_copy() {
        for input in [
            *b"text",
            *b"\0e\xcc\x81",
            *b"ok\xff\0",
            *b"ok\xe2\x82",
            *b"\xc0\x80\0\0",
            *b"\xed\xa0\x80\0",
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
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
    fn into_bytes_cow_array_borrowed_copies_storage() {
        for input in [
            *b"text",
            *b"\0e\xcc\x81",
            *b"ok\xff\0",
            *b"ok\xe2\x82",
            *b"\xc0\x80\0\0",
            *b"\xed\xa0\x80\0",
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let bytes = AsBytes::into_bytes(storage);
            assert_eq!(bytes, input);
            if !input.is_empty() {
                assert_ne!(bytes.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_bytes_cow_array_owned_copies_storage() {
        for input in [
            *b"text",
            *b"\0e\xcc\x81",
            *b"ok\xff\0",
            *b"ok\xe2\x82",
            *b"\xc0\x80\0\0",
            *b"\xed\xa0\x80\0",
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let bytes = AsBytes::into_bytes(storage);
            assert_eq!(bytes, input);
            if !input.is_empty() {
                assert_ne!(bytes.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_bytes_empty_borrowed_cow_array() {
        let source = [];
        let storage: Cow<'_, [u8; 0]> = Cow::Borrowed(&source);
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"");
    }

    #[test]
    fn into_bytes_empty_owned_cow_array() {
        let storage: Cow<'_, [u8; 0]> = Cow::Owned([]);
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"");
    }

    #[test]
    fn into_cow_shared_reference_borrows_contents() {
        let source: Cow<'_, [u8; 2]> = Cow::Owned(*b"a\xff");
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, [u8]> = IntoCow::into_cow(&source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_mutable_reference_borrows_contents() {
        let mut source: Cow<'_, [u8; 2]> = Cow::Owned(*b"a\xff");
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, [u8]> = IntoCow::into_cow(&mut source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_borrowed_array_becomes_borrowed_slice() {
        let source = *b"a\xff";
        let storage: Cow<'_, [u8; 2]> = Cow::Borrowed(&source);
        let value: Cow<'_, [u8]> = IntoCow::into_cow(storage);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(value.as_ref(), b"a\xff");
        assert_eq!(value.as_ptr(), source.as_ptr());
    }

    #[test]
    fn into_cow_owned_array_becomes_owned_vector() {
        let storage: Cow<'_, [u8; 2]> = Cow::Owned(*b"a\xff");
        let value: Cow<'_, [u8]> = IntoCow::into_cow(storage);
        assert!(matches!(value, Cow::Owned(_)));
        assert_eq!(value.as_ref(), b"a\xff");
    }

    #[test]
    fn try_borrow_str_cow_array_borrowed_borrows_valid_utf8() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_borrow_str_cow_array_borrowed_reports_invalid_utf8() {
        for (input, valid_up_to, error_len) in [
            (*b"ok\xff\0", 2, Some(1)),
            (*b"ok\xe2\x82", 2, None),
            (*b"\xc0\x80\0\0", 0, Some(1)),
            (*b"\xed\xa0\x80\0", 0, Some(1)),
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
            let error = AsBytes::try_borrow_str(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_borrow_str_cow_array_owned_borrows_valid_utf8() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_borrow_str_cow_array_owned_reports_invalid_utf8() {
        for (input, valid_up_to, error_len) in [
            (*b"ok\xff\0", 2, Some(1)),
            (*b"ok\xe2\x82", 2, None),
            (*b"\xc0\x80\0\0", 0, Some(1)),
            (*b"\xed\xa0\x80\0", 0, Some(1)),
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
            let error = AsBytes::try_borrow_str(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_to_string_cow_array_borrowed_copies_valid_utf8() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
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
    fn try_to_string_cow_array_borrowed_reports_invalid_utf8_without_changing_storage() {
        for (input, valid_up_to, error_len) in [
            (*b"ok\xff\0", 2, Some(1)),
            (*b"ok\xe2\x82", 2, None),
            (*b"\xc0\x80\0\0", 0, Some(1)),
            (*b"\xed\xa0\x80\0", 0, Some(1)),
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
            let error = AsBytes::try_to_string(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_to_string_cow_array_owned_copies_valid_utf8() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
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
    fn try_to_string_cow_array_owned_reports_invalid_utf8_without_changing_storage() {
        for (input, valid_up_to, error_len) in [
            (*b"ok\xff\0", 2, Some(1)),
            (*b"ok\xe2\x82", 2, None),
            (*b"\xc0\x80\0\0", 0, Some(1)),
            (*b"\xed\xa0\x80\0", 0, Some(1)),
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
            let error = AsBytes::try_to_string(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn to_string_lossy_cow_array_borrowed_borrows_valid_utf8() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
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
    fn to_string_lossy_cow_array_borrowed_owns_replacement_text() {
        for (input, expected) in [
            (*b"ok\xff\0", "ok�\0"),
            (*b"ok\xe2\x82", "ok�"),
            (*b"\xc0\x80\0\0", "��\0\0"),
            (*b"\xed\xa0\x80\0", "���\0"),
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
            let value = AsBytes::to_string_lossy(&storage);
            assert!(matches!(value, Cow::Owned(_)));
            assert_eq!(value, expected);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn to_string_lossy_cow_array_owned_borrows_valid_utf8() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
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
    fn to_string_lossy_cow_array_owned_owns_replacement_text() {
        for (input, expected) in [
            (*b"ok\xff\0", "ok�\0"),
            (*b"ok\xe2\x82", "ok�"),
            (*b"\xc0\x80\0\0", "��\0\0"),
            (*b"\xed\xa0\x80\0", "���\0"),
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
            let value = AsBytes::to_string_lossy(&storage);
            assert!(matches!(value, Cow::Owned(_)));
            assert_eq!(value, expected);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_into_string_cow_array_borrowed_copies_storage() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::try_into_string(storage).unwrap();
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_cow_array_borrowed_error_returns_original() {
        for (input, valid_up_to, error_len) in [
            (*b"ok\xff\0", 2, Some(1)),
            (*b"ok\xe2\x82", 2, None),
            (*b"\xc0\x80\0\0", 0, Some(1)),
            (*b"\xed\xa0\x80\0", 0, Some(1)),
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let error = AsBytes::try_into_string(storage).unwrap_err();
            assert_eq!(error.utf8_error().valid_up_to(), valid_up_to);
            assert_eq!(error.utf8_error().error_len(), error_len);
            let bytes = error.into_inner();
            assert!(matches!(&bytes, Cow::Borrowed(_)));
            assert_eq!(AsBytes::as_bytes(&bytes), &input[..]);
            if !input.is_empty() {
                assert_eq!(AsBytes::as_bytes(&bytes).as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_cow_array_owned_copies_storage() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::try_into_string(storage).unwrap();
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_cow_array_owned_error_returns_original() {
        for (input, valid_up_to, error_len) in [
            (*b"ok\xff\0", 2, Some(1)),
            (*b"ok\xe2\x82", 2, None),
            (*b"\xc0\x80\0\0", 0, Some(1)),
            (*b"\xed\xa0\x80\0", 0, Some(1)),
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
            let error = AsBytes::try_into_string(storage).unwrap_err();
            assert_eq!(error.utf8_error().valid_up_to(), valid_up_to);
            assert_eq!(error.utf8_error().error_len(), error_len);
            let bytes = error.into_inner();
            assert!(matches!(&bytes, Cow::Owned(_)));
            assert_eq!(AsBytes::as_bytes(&bytes), &input[..]);
        }
    }

    #[test]
    fn try_into_string_empty_borrowed_cow_array() {
        let source = [];
        let storage: Cow<'_, [u8; 0]> = Cow::Borrowed(&source);
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "");
    }

    #[test]
    fn try_into_string_empty_owned_cow_array() {
        let storage: Cow<'_, [u8; 0]> = Cow::Owned([]);
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "");
    }

    #[test]
    fn into_string_lossy_cow_array_borrowed_valid_utf8_copies_storage() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_string_lossy_cow_array_borrowed_replaces_invalid_utf8() {
        for (input, expected) in [
            (*b"ok\xff\0", "ok�\0"),
            (*b"ok\xe2\x82", "ok�"),
            (*b"\xc0\x80\0\0", "��\0\0"),
            (*b"\xed\xa0\x80\0", "���\0"),
        ] {
            let source = input;
            let storage: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
        }
    }

    #[test]
    fn into_string_lossy_cow_array_owned_valid_utf8_copies_storage() {
        for (input, expected) in [
            (*b"text", "text"),
            (*b"\xc3\xa9ab", "éab"),
            (*b"\0e\xcc\x81", "\0e\u{301}"),
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_string_lossy_cow_array_owned_replaces_invalid_utf8() {
        for (input, expected) in [
            (*b"ok\xff\0", "ok�\0"),
            (*b"ok\xe2\x82", "ok�"),
            (*b"\xc0\x80\0\0", "��\0\0"),
            (*b"\xed\xa0\x80\0", "���\0"),
        ] {
            let storage: Cow<'_, [u8; 4]> = Cow::Owned(input);
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
        }
    }

    #[test]
    fn into_string_lossy_empty_borrowed_cow_array() {
        let source = [];
        let storage: Cow<'_, [u8; 0]> = Cow::Borrowed(&source);
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "");
    }

    #[test]
    fn into_string_lossy_empty_owned_cow_array() {
        let storage: Cow<'_, [u8; 0]> = Cow::Owned([]);
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "");
    }

    #[test]
    fn box_into_bytes_borrowed_cow_array_copies() {
        let source = *b"text";
        let storage = Box::new(Cow::<'_, [u8; 4]>::Borrowed(&source));
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn box_into_bytes_owned_cow_array_copies() {
        let source = *b"text";
        let storage = Box::new(Cow::<'_, [u8; 4]>::Owned(source));
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn rc_into_bytes_large_borrowed_cow_array_on_small_stack() {
        static SOURCE: [u8; LARGE_ARRAY_LEN] = [0xff; LARGE_ARRAY_LEN];
        // Construct the large enum outside the small worker stack.
        let storage: Box<Cow<'static, [u8; LARGE_ARRAY_LEN]>> = Box::new(Cow::Borrowed(&SOURCE));
        let value = thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || {
                let storage: Rc<Cow<'static, [u8; LARGE_ARRAY_LEN]>> = Rc::from(storage);
                AsBytes::into_bytes(storage)
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(value, vec![0xff; LARGE_ARRAY_LEN]);
    }

    #[test]
    fn rc_into_bytes_large_owned_cow_array_on_small_stack() {
        // Construct the large enum outside the small worker stack.
        let storage: Box<Cow<'static, [u8; LARGE_ARRAY_LEN]>> =
            Box::new(Cow::Owned([0xff; LARGE_ARRAY_LEN]));
        let value = thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || {
                let storage: Rc<Cow<'static, [u8; LARGE_ARRAY_LEN]>> = Rc::from(storage);
                AsBytes::into_bytes(storage)
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(value, vec![0xff; LARGE_ARRAY_LEN]);
    }

    #[test]
    fn arc_into_bytes_large_borrowed_cow_array_on_small_stack() {
        static SOURCE: [u8; LARGE_ARRAY_LEN] = [0xff; LARGE_ARRAY_LEN];
        // Construct the large enum outside the small worker stack.
        let storage: Box<Cow<'static, [u8; LARGE_ARRAY_LEN]>> = Box::new(Cow::Borrowed(&SOURCE));
        let value = thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || {
                let storage: Arc<Cow<'static, [u8; LARGE_ARRAY_LEN]>> = Arc::from(storage);
                AsBytes::into_bytes(storage)
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(value, vec![0xff; LARGE_ARRAY_LEN]);
    }

    #[test]
    fn arc_into_bytes_large_owned_cow_array_on_small_stack() {
        // Construct the large enum outside the small worker stack.
        let storage: Box<Cow<'static, [u8; LARGE_ARRAY_LEN]>> =
            Box::new(Cow::Owned([0xff; LARGE_ARRAY_LEN]));
        let value = thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || {
                let storage: Arc<Cow<'static, [u8; LARGE_ARRAY_LEN]>> = Arc::from(storage);
                AsBytes::into_bytes(storage)
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(value, vec![0xff; LARGE_ARRAY_LEN]);
    }

    #[test]
    fn box_into_string_borrowed_cow_array_copies() {
        let source = *b"text";
        let storage = Box::new(Cow::<'_, [u8; 4]>::Borrowed(&source));
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn box_into_string_borrowed_cow_array_error_returns_original() {
        let source = *b"ok\xff";
        let storage = Box::new(Cow::<'_, [u8; 3]>::Borrowed(&source));
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert!(matches!(&*value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn box_into_string_owned_cow_array_copies() {
        let source = *b"text";
        let storage = Box::new(Cow::<'_, [u8; 4]>::Owned(source));
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn box_into_string_owned_cow_array_error_returns_original() {
        let source = *b"ok\xff";
        let storage = Box::new(Cow::<'_, [u8; 3]>::Owned(source));
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert!(matches!(&*value, Cow::Owned(_)));
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn rc_into_string_large_borrowed_cow_array_on_small_stack() {
        static SOURCE: [u8; LARGE_ARRAY_LEN] = [b'a'; LARGE_ARRAY_LEN];
        // Construct the large enum outside the small worker stack.
        let storage: Box<Cow<'static, [u8; LARGE_ARRAY_LEN]>> = Box::new(Cow::Borrowed(&SOURCE));
        let value = thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || {
                let storage: Rc<Cow<'static, [u8; LARGE_ARRAY_LEN]>> = Rc::from(storage);
                AsBytes::try_into_string(storage).unwrap()
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(value, "a".repeat(LARGE_ARRAY_LEN));
    }

    #[test]
    fn rc_into_string_borrowed_cow_array_returns_original_on_error() {
        let source = *b"ok\xff";
        let storage: Rc<Cow<'_, [u8; 3]>> = Rc::new(Cow::Borrowed(&source));
        let address = Rc::as_ptr(&storage);
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let recovered = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&recovered), b"ok\xff");
        assert_eq!(Rc::as_ptr(&recovered), address);
        assert!(matches!(&*recovered, Cow::Borrowed(_)));
    }

    #[test]
    fn rc_into_string_large_owned_cow_array_on_small_stack() {
        // Construct the large enum outside the small worker stack.
        let storage: Box<Cow<'static, [u8; LARGE_ARRAY_LEN]>> =
            Box::new(Cow::Owned([b'a'; LARGE_ARRAY_LEN]));
        let value = thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || {
                let storage: Rc<Cow<'static, [u8; LARGE_ARRAY_LEN]>> = Rc::from(storage);
                AsBytes::try_into_string(storage).unwrap()
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(value, "a".repeat(LARGE_ARRAY_LEN));
    }

    #[test]
    fn rc_into_string_owned_cow_array_returns_original_on_error() {
        let storage: Rc<Cow<'_, [u8; 3]>> = Rc::new(Cow::Owned(*b"ok\xff"));
        let address = Rc::as_ptr(&storage);
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let recovered = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&recovered), b"ok\xff");
        assert_eq!(Rc::as_ptr(&recovered), address);
        assert!(matches!(&*recovered, Cow::Owned(_)));
    }

    #[test]
    fn arc_into_string_large_borrowed_cow_array_on_small_stack() {
        static SOURCE: [u8; LARGE_ARRAY_LEN] = [b'a'; LARGE_ARRAY_LEN];
        // Construct the large enum outside the small worker stack.
        let storage: Box<Cow<'static, [u8; LARGE_ARRAY_LEN]>> = Box::new(Cow::Borrowed(&SOURCE));
        let value = thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || {
                let storage: Arc<Cow<'static, [u8; LARGE_ARRAY_LEN]>> = Arc::from(storage);
                AsBytes::try_into_string(storage).unwrap()
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(value, "a".repeat(LARGE_ARRAY_LEN));
    }

    #[test]
    fn arc_into_string_borrowed_cow_array_returns_original_on_error() {
        let source = *b"ok\xff";
        let storage: Arc<Cow<'_, [u8; 3]>> = Arc::new(Cow::Borrowed(&source));
        let address = Arc::as_ptr(&storage);
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let recovered = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&recovered), b"ok\xff");
        assert_eq!(Arc::as_ptr(&recovered), address);
        assert!(matches!(&*recovered, Cow::Borrowed(_)));
    }

    #[test]
    fn arc_into_string_large_owned_cow_array_on_small_stack() {
        // Construct the large enum outside the small worker stack.
        let storage: Box<Cow<'static, [u8; LARGE_ARRAY_LEN]>> =
            Box::new(Cow::Owned([b'a'; LARGE_ARRAY_LEN]));
        let value = thread::Builder::new()
            .stack_size(64 * 1024)
            .spawn(move || {
                let storage: Arc<Cow<'static, [u8; LARGE_ARRAY_LEN]>> = Arc::from(storage);
                AsBytes::try_into_string(storage).unwrap()
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(value, "a".repeat(LARGE_ARRAY_LEN));
    }

    #[test]
    fn arc_into_string_owned_cow_array_returns_original_on_error() {
        let storage: Arc<Cow<'_, [u8; 3]>> = Arc::new(Cow::Owned(*b"ok\xff"));
        let address = Arc::as_ptr(&storage);
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let recovered = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&recovered), b"ok\xff");
        assert_eq!(Arc::as_ptr(&recovered), address);
        assert!(matches!(&*recovered, Cow::Owned(_)));
    }

    #[test]
    fn borrow_borrowed_preserves_trait_view() {
        let source = *b"a\xffbc";
        let value: Cow<'_, [u8; 4]> = Cow::Borrowed(&source);
        let borrowed: &[u8; 4] = std::borrow::Borrow::borrow(&value);
        assert_eq!(AsBytes::as_bytes(&value), b"a\xffbc");
        assert_eq!(AsBytes::as_bytes(borrowed), b"a\xffbc");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&value),
            AsBytes::as_bytes(borrowed)
        ));
    }

    #[test]
    fn borrow_owned_preserves_trait_view() {
        let source = *b"a\xffbc";
        let value: Cow<'_, [u8; 4]> = Cow::Owned(source);
        let borrowed: &[u8; 4] = std::borrow::Borrow::borrow(&value);
        assert_eq!(AsBytes::as_bytes(&value), b"a\xffbc");
        assert_eq!(AsBytes::as_bytes(borrowed), b"a\xffbc");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&value),
            AsBytes::as_bytes(borrowed)
        ));
    }

    #[test]
    fn to_owned_borrowed_cow_preserves_contents() {
        let buffer = *b"a\xff";
        let source: Cow<'_, [u8; 2]> = Cow::Borrowed(&buffer);
        let value: Cow<'_, [u8; 2]> = ToOwned::to_owned(&source);
        assert_eq!(AsBytes::as_bytes(&value), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }

    #[test]
    fn to_owned_owned_cow_preserves_contents() {
        let buffer = *b"a\xff";
        let source: Cow<'_, [u8; 2]> = Cow::Owned(buffer);
        let value: Cow<'_, [u8; 2]> = ToOwned::to_owned(&source);
        assert_eq!(AsBytes::as_bytes(&value), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }

    #[test]
    fn clone_into_borrowed_cow_preserves_contents() {
        let buffer = *b"a\xff";
        let source: Cow<'_, [u8; 2]> = Cow::Borrowed(&buffer);
        let mut value: Cow<'_, [u8; 2]> = Cow::Owned(*b"zz");
        ToOwned::clone_into(&source, &mut value);
        assert_eq!(AsBytes::as_bytes(&value), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }

    #[test]
    fn clone_into_owned_cow_preserves_contents() {
        let buffer = *b"a\xff";
        let source: Cow<'_, [u8; 2]> = Cow::Owned(buffer);
        let mut value: Cow<'_, [u8; 2]> = Cow::Owned(*b"zz");
        ToOwned::clone_into(&source, &mut value);
        assert_eq!(AsBytes::as_bytes(&value), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }
}
