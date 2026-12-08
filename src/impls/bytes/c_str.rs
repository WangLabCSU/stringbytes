use std::borrow::Cow;
use std::ffi::CStr;

use crate::impls::impl_as_bytes;
use crate::{Sealed, Token};

impl_as_bytes!(
    /// Exposes the contents of the C string without its trailing NUL.
    ///
    /// Unlike the inherent [`CStr::to_bytes`], which borrows a slice,
    /// [`AsBytes::to_bytes`](crate::AsBytes::to_bytes) returns a copied vector. Use
    /// `AsBytes::to_bytes(value)` to select the trait method.
    ///
    /// Consuming a [`Box<CStr>`](Box) through [`into_bytes`](crate::AsBytes::into_bytes)
    /// reuses its allocation and removes the terminator. References,
    /// [`Rc<CStr>`](std::rc::Rc), and [`Arc<CStr>`](std::sync::Arc) copy the contents.
    ///
    /// C strings need not contain valid UTF-8. Checked and lossy string
    /// conversions validate their contents. A failed consuming conversion returns
    /// the original pointer with the trailing NUL intact.
    CStr {
        /// Returns the bytes without the trailing NUL, as in [`CStr::to_bytes`].
        #[inline]
        fn as_bytes(&self) -> &[u8] {
            CStr::to_bytes(self)
        }
    }
);

impl Sealed for CStr {
    /// Converts the boxed C string into bytes, removing the trailing NUL and
    /// reusing its allocation.
    #[inline]
    fn box_into_bytes(self: Box<Self>, _: Token) -> Vec<u8> {
        // Both conversions transfer the allocation. Removing the terminator
        // changes the length, leaving its byte available as spare capacity.
        self.into_c_string().into_bytes()
    }
}

/// Borrows the C string without copying, including its trailing NUL.
impl crate::IntoCow for &CStr {
    type Borrowed = CStr;

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(self)
    }
}

/// Borrows the C string without copying, including its trailing NUL.
impl crate::IntoCow for &mut CStr {
    type Borrowed = CStr;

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
    use std::ffi::CStr;
    use std::ffi::CString;

    use crate::{AsBytes, IntoCow};

    #[test]
    fn as_bytes_c_str_exposes_stable_contents() {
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
            let source = CString::new(input).unwrap();
            let storage = source.as_c_str();
            assert_eq!(AsBytes::as_bytes(storage), input);
            let address = AsBytes::as_bytes(storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(storage), input);
            assert_eq!(AsBytes::as_bytes(storage).as_ptr(), address);
        }
    }

    #[test]
    fn to_bytes_c_str_returns_an_independent_copy() {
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
            let source = CString::new(input).unwrap();
            let storage = source.as_c_str();
            let mut bytes = AsBytes::to_bytes(storage);
            assert_eq!(bytes, input);
            if !bytes.is_empty() {
                assert_ne!(bytes.as_ptr(), AsBytes::as_bytes(storage).as_ptr());
                bytes[0] ^= 0xff;
            }
            assert_eq!(AsBytes::as_bytes(storage), input);
        }
    }

    #[test]
    fn into_cow_shared_reference_borrows_contents() {
        let source = CString::from(c"a\xff").into_boxed_c_str();
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, CStr> = IntoCow::into_cow(source.as_ref());
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_mutable_reference_borrows_contents() {
        let mut source = CString::from(c"a\xff").into_boxed_c_str();
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, CStr> = IntoCow::into_cow(source.as_mut());
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn try_borrow_str_c_str_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "e\u{301}"] {
            let input = expected.as_bytes();
            let source = CString::new(input).unwrap();
            let storage = source.as_c_str();
            let value = AsBytes::try_borrow_str(storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(storage)));
        }
    }

    #[test]
    fn try_borrow_str_c_str_reports_invalid_utf8() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let source = CString::new(input).unwrap();
            let storage = source.as_c_str();
            let error = AsBytes::try_borrow_str(storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(storage), input);
        }
    }

    #[test]
    fn try_to_string_c_str_copies_valid_utf8() {
        for expected in ["", "text", "é说明", "e\u{301}"] {
            let input = expected.as_bytes();
            let source = CString::new(input).unwrap();
            let storage = source.as_c_str();
            let mut value = AsBytes::try_to_string(storage).unwrap();
            assert_eq!(value, expected);
            if !value.is_empty() {
                assert_ne!(value.as_ptr(), AsBytes::as_bytes(storage).as_ptr());
            }
            value.make_ascii_uppercase();
            assert_eq!(AsBytes::as_bytes(storage), input);
        }
    }

    #[test]
    fn try_to_string_c_str_reports_invalid_utf8_without_changing_storage() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let source = CString::new(input).unwrap();
            let storage = source.as_c_str();
            let error = AsBytes::try_to_string(storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(storage), input);
        }
    }

    #[test]
    fn to_string_lossy_c_str_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "e\u{301}"] {
            let input = expected.as_bytes();
            let source = CString::new(input).unwrap();
            let storage = source.as_c_str();
            let value = AsBytes::to_string_lossy(storage);
            assert!(matches!(value, Cow::Borrowed(_)));
            assert_eq!(value, expected);
            // Empty buffers may borrow the standard library's static empty string.
            if !value.is_empty() {
                assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(storage)));
            }
        }
    }

    #[test]
    fn to_string_lossy_c_str_owns_replacement_text() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let source = CString::new(input).unwrap();
            let storage = source.as_c_str();
            let value = AsBytes::to_string_lossy(storage);
            assert!(matches!(value, Cow::Owned(_)));
            assert_eq!(value, expected);
            assert_eq!(AsBytes::as_bytes(storage), input);
        }
    }

    #[test]
    fn box_into_bytes_c_str_reuses_allocation() {
        for (input, expected) in [
            (b"\0".as_slice(), ""),
            (b"text\0", "text"),
            ("é说明\0".as_bytes(), "é说明"),
        ] {
            let storage: Box<CStr> = Box::<CStr>::from(CStr::from_bytes_with_nul(input).unwrap());
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = input.len();
            let value = AsBytes::into_bytes(storage);
            assert_eq!(value, expected.as_bytes());
            assert_eq!(value.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn box_into_string_c_str_reuses_allocation() {
        for (input, expected) in [
            (b"\0".as_slice(), ""),
            (b"text\0", "text"),
            ("é说明\0".as_bytes(), "é说明"),
        ] {
            let storage: Box<CStr> = Box::<CStr>::from(CStr::from_bytes_with_nul(input).unwrap());
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = input.len();
            let value = AsBytes::try_into_string(storage).unwrap();
            assert_eq!(value, expected);
            assert_eq!(value.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn box_into_string_c_str_error_keeps_allocation() {
        let storage = Box::<CStr>::from(c"ok\xff");
        let address = AsBytes::as_bytes(&storage).as_ptr();

        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(value.to_bytes_with_nul().last(), Some(&0));
        assert_eq!(
            value.to_bytes_with_nul().len(),
            AsBytes::as_bytes(&value).len() + 1
        );
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn borrow_c_str_exposes_same_slice() {
        let source = c"a\xff";
        let borrowed: &std::ffi::CStr = std::borrow::Borrow::borrow(source);
        assert_eq!(AsBytes::as_bytes(source), b"a\xff");
        assert_eq!(AsBytes::as_bytes(borrowed), b"a\xff");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(source),
            AsBytes::as_bytes(borrowed)
        ));
    }

    #[test]
    fn to_owned_c_str_preserves_contents() {
        let source = c"a\xff";
        let owned: std::ffi::CString = ToOwned::to_owned(source);
        assert_eq!(AsBytes::as_bytes(&owned), b"a\xff");
        assert_eq!(AsBytes::as_bytes(source), b"a\xff");
    }

    #[test]
    fn clone_into_c_str_replaces_contents() {
        let source = c"a\xff";
        let mut target: std::ffi::CString = std::ffi::CString::from(c"old");
        ToOwned::clone_into(source, &mut target);
        assert_eq!(AsBytes::as_bytes(&target), b"a\xff");
        assert_eq!(AsBytes::as_bytes(source), b"a\xff");
    }

    #[test]
    fn into_std_cow_c_str_preserves_borrowed_bytes() {
        let source = c"a\xff";
        let bytes = AsBytes::as_bytes(&source);
        assert_eq!(bytes, b"a\xff");
        let value: std::borrow::Cow<'_, std::ffi::CStr> = source.into();
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(&value), b"a\xff");
        assert!(std::ptr::eq(AsBytes::as_bytes(&value), bytes));
    }
}
