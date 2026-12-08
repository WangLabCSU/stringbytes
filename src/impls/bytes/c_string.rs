use std::borrow::Cow;
use std::ffi::CString;

use crate::impls::{impl_as_bytes, impl_sealed_for_sized};

impl_as_bytes!(
    /// Exposes the contents of the C string without its trailing NUL.
    ///
    /// [`into_bytes`](crate::AsBytes::into_bytes) removes the terminator and
    /// transfers the allocation to the vector. [`try_into_string`](crate::AsBytes::try_into_string)
    /// validates UTF-8 and reuses that allocation on success. On failure, the
    /// error retains the original [`CString`], including its trailing NUL.
    /// The error's byte view excludes the terminator, just like [`CString::as_bytes`].
    ///
    /// C strings need not contain valid UTF-8. Checked and lossy string
    /// conversions validate their contents.
    CString {
        /// Returns the bytes without the trailing NUL, as in [`CString::as_bytes`].
        #[inline]
        fn as_bytes(&self) -> &[u8] {
            CString::as_bytes(self)
        }

        /// Converts the contents into bytes, removing the trailing NUL and reusing
        /// the allocation.
        #[inline]
        fn into_bytes(self) -> Vec<u8> {
            CString::into_bytes(self)
        }
    }
);

impl_sealed_for_sized!(CString);

/// Transfers the C string without copying, retaining its trailing NUL.
impl crate::IntoCow for CString {
    type Borrowed = std::ffi::CStr;

    /// Transfers the owned value without copying its contents.
    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Owned(self)
    }
}

/// Borrows the referenced contents without copying.
impl crate::IntoCow for &CString {
    type Borrowed = std::ffi::CStr;

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(self.as_c_str())
    }
}

/// Borrows the referenced contents without copying.
impl crate::IntoCow for &mut CString {
    type Borrowed = std::ffi::CStr;

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(self.as_c_str())
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::ffi::CString;
    use std::rc::Rc;
    use std::sync::Arc;

    use crate::{AsBytes, IntoCow};

    #[test]
    fn as_bytes_c_string_exposes_stable_contents() {
        for input in [
            b"".as_slice(),
            b"text",
            "é说明".as_bytes(),
            b"e\xcc\x81",
            b"ok\xff",
            b"ok\xe2\x82",
            b"\xc0\x80",
            b"\xed\xa0\x80",
        ] {
            let storage = CString::new(input).unwrap();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_c_string_matches_deref() {
        for input in [
            b"".as_slice(),
            b"text",
            "é说明".as_bytes(),
            b"e\xcc\x81",
            b"ok\xff",
            b"ok\xe2\x82",
            b"\xc0\x80",
            b"\xed\xa0\x80",
        ] {
            let storage = CString::new(input).unwrap();
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn to_bytes_c_string_returns_an_independent_copy() {
        for input in [
            b"".as_slice(),
            b"text",
            "é说明".as_bytes(),
            b"e\xcc\x81",
            b"ok\xff",
            b"ok\xe2\x82",
            b"\xc0\x80",
            b"\xed\xa0\x80",
        ] {
            let storage = CString::new(input).unwrap();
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
    fn into_bytes_c_string_reuses_buffer() {
        for input in [
            b"".as_slice(),
            b"text",
            "é说明".as_bytes(),
            b"e\xcc\x81",
            b"ok\xff",
            b"ok\xe2\x82",
            b"\xc0\x80",
            b"\xed\xa0\x80",
        ] {
            let storage = CString::new(input).unwrap();
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = storage.as_bytes_with_nul().len();
            let bytes = AsBytes::into_bytes(storage);
            assert_eq!(bytes, input);
            assert_eq!(bytes.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(bytes.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_cow_shared_reference_borrows_contents() {
        let source = CString::from(c"a\xff");
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, std::ffi::CStr> = IntoCow::into_cow(&source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_mutable_reference_borrows_contents() {
        let mut source = CString::from(c"a\xff");
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, std::ffi::CStr> = IntoCow::into_cow(&mut source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_preserves_allocation_and_nul() {
        let source = CString::from(c"a\xff");
        let address = source.as_ptr();
        let value: Cow<'_, std::ffi::CStr> = IntoCow::into_cow(source);
        assert!(matches!(value, Cow::Owned(_)));
        assert_eq!(value.to_bytes_with_nul(), b"a\xff\0");
        assert_eq!(value.as_ptr(), address);
        assert_eq!(AsBytes::as_bytes(&value), b"a\xff");
    }

    #[test]
    fn try_borrow_str_c_string_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "e\u{301}"] {
            let input = expected.as_bytes();
            let storage = CString::new(input).unwrap();
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_borrow_str_c_string_reports_invalid_utf8() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let storage = CString::new(input).unwrap();
            let error = AsBytes::try_borrow_str(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_to_string_c_string_copies_valid_utf8() {
        for expected in ["", "text", "é说明", "e\u{301}"] {
            let input = expected.as_bytes();
            let storage = CString::new(input).unwrap();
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
    fn try_to_string_c_string_reports_invalid_utf8_without_changing_storage() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let storage = CString::new(input).unwrap();
            let error = AsBytes::try_to_string(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn to_string_lossy_c_string_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "e\u{301}"] {
            let input = expected.as_bytes();
            let storage = CString::new(input).unwrap();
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
    fn to_string_lossy_c_string_owns_replacement_text() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let storage = CString::new(input).unwrap();
            let value = AsBytes::to_string_lossy(&storage);
            assert!(matches!(value, Cow::Owned(_)));
            assert_eq!(value, expected);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_into_string_c_string_reuses_buffer() {
        for expected in ["", "text", "é说明", "e\u{301}"] {
            let input = expected.as_bytes();
            let storage = CString::new(input).unwrap();
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = storage.as_bytes_with_nul().len();
            let value = AsBytes::try_into_string(storage).unwrap();
            assert_eq!(value, expected);
            assert_eq!(value.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_c_string_error_keeps_buffer() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let storage = CString::new(input).unwrap();
            let address = AsBytes::as_bytes(&storage).as_ptr();

            let error = AsBytes::try_into_string(storage).unwrap_err();
            assert_eq!(error.utf8_error().valid_up_to(), valid_up_to);
            assert_eq!(error.utf8_error().error_len(), error_len);
            let bytes = error.into_inner();
            assert_eq!(bytes.as_bytes_with_nul().last(), Some(&0));
            assert_eq!(
                bytes.as_bytes_with_nul().len(),
                AsBytes::as_bytes(&bytes).len() + 1
            );
            assert_eq!(AsBytes::as_bytes(&bytes), input);

            assert_eq!(AsBytes::as_bytes(&bytes).as_ptr(), address);
        }
    }

    #[test]
    fn into_string_lossy_c_string_valid_utf8_reuses_buffer() {
        for expected in ["", "text", "é说明", "e\u{301}"] {
            let input = expected.as_bytes();
            let storage = CString::new(input).unwrap();
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = storage.as_bytes_with_nul().len();
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
            assert_eq!(value.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_string_lossy_c_string_replaces_invalid_utf8() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let storage = CString::new(input).unwrap();
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
        }
    }

    #[test]
    fn box_into_bytes_c_string_reuses_inner_buffer() {
        let storage: Box<CString> = Box::new(CString::new("text").unwrap());
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = 5;
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn rc_into_bytes_c_string_reuses_inner_buffer() {
        let storage: Rc<CString> = Rc::new(CString::new("text").unwrap());
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = 5;
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn arc_into_bytes_c_string_reuses_inner_buffer() {
        let storage: Arc<CString> = Arc::new(CString::new("text").unwrap());
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = 5;
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn box_into_string_c_string_reuses_inner_buffer() {
        let storage: Box<CString> = Box::new(CString::new("text").unwrap());
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = 5;
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn rc_into_string_c_string_reuses_inner_buffer() {
        let storage: Rc<CString> = Rc::new(CString::new("text").unwrap());
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = 5;
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn arc_into_string_c_string_reuses_inner_buffer() {
        let storage: Arc<CString> = Arc::new(CString::new("text").unwrap());
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = 5;
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn borrow_c_string_exposes_same_slice() {
        let source = std::ffi::CString::from(c"a\xff");
        let borrowed: &std::ffi::CStr = std::borrow::Borrow::borrow(&source);
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
        assert_eq!(AsBytes::as_bytes(borrowed), b"a\xff");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&source),
            AsBytes::as_bytes(borrowed)
        ));
    }

    #[test]
    fn to_owned_c_string_preserves_contents() {
        let source = std::ffi::CString::from(c"a\xff");
        let owned: std::ffi::CString = ToOwned::to_owned(&source);
        assert_eq!(AsBytes::as_bytes(&owned), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }

    #[test]
    fn clone_into_c_string_replaces_contents() {
        let source = std::ffi::CString::from(c"a\xff");
        let mut target: std::ffi::CString = std::ffi::CString::from(c"old");
        ToOwned::clone_into(&source, &mut target);
        assert_eq!(AsBytes::as_bytes(&target), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }

    #[test]
    fn into_std_cow_c_string_preserves_owned_buffer() {
        let source = std::ffi::CString::from(c"a\xff");
        let address = AsBytes::as_bytes(&source).as_ptr();
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
        let value: std::borrow::Cow<'_, std::ffi::CStr> = source.into();
        assert!(matches!(value, Cow::Owned(_)));
        assert_eq!(AsBytes::as_bytes(&value), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
        let owned = value.into_owned();
        assert_eq!(AsBytes::as_bytes(&owned), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&owned).as_ptr(), address);
        assert_eq!(owned.as_bytes_with_nul(), b"a\xff\0");
    }
}
