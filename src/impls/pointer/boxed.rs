//! `Box<T>` does not implement `IntoCow`; borrow its contents for that conversion.
//!
//! ```compile_fail,E0277
//! use stringbytes::IntoCow;
//!
//! fn convert<T: IntoCow>(_: T) {}
//! convert(Box::new(String::from("text")));
//! ```

use std::borrow::Cow;

use crate::impls::pointer::impl_as_bytes_for_pointer;

impl_as_bytes_for_pointer!(
    /// Borrows the boxed value's bytes and delegates string conversions to `T`.
    ///
    /// [`into_bytes`](crate::AsBytes::into_bytes) and successful
    /// [`try_into_string`](crate::AsBytes::try_into_string) calls transfer the box's
    /// allocation or an inner buffer when `T` supports it, and copy otherwise.
    /// Copying conversions leave the boxed value unchanged.
    /// UTF-8 validation follows `T`'s string conversions.
    Box<T> {
        #[inline]
        fn into_bytes(self) -> Vec<u8> {
            T::box_into_bytes(self, crate::Token)
        }

        /// Consumes the pointer using the pointed-to value's string conversion.
        ///
        /// # Errors
        ///
        /// Returns [`FromUtf8Error`](crate::FromUtf8Error) containing the original
        /// pointer if the bytes are not valid UTF-8.
        #[inline]
        fn try_into_string(self) -> Result<String, crate::FromUtf8Error<Self>> {
            T::box_into_string(self, crate::Token)
        }
    }
);

/// Borrows the boxed text without checking UTF-8. Consuming transfers the
/// box's allocation or an owned inner buffer, and copies borrowed text.
impl<T: crate::AsStr + ?Sized> crate::AsStr for Box<T> {
    #[inline]
    fn as_str(&self) -> &str {
        T::as_str(&**self)
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::cell::RefCell;
    use std::io::IoSlice;
    use std::io::IoSliceMut;
    use std::rc::Rc;
    use std::sync::Arc;

    use crate::impls::impl_sealed_for_sized;
    use crate::{AsBytes, AsStr};

    // Records dispatch only; each test asserts its own expected calls.
    struct RecordingStorage<'a> {
        bytes: &'a [u8],
        calls: &'a RefCell<Vec<&'static str>>,
    }

    impl_sealed_for_sized!(RecordingStorage<'_>);

    impl AsBytes for RecordingStorage<'_> {
        fn as_bytes(&self) -> &[u8] {
            self.calls.borrow_mut().push("as_bytes");
            self.bytes
        }

        fn to_bytes(&self) -> Vec<u8> {
            self.calls.borrow_mut().push("to_bytes");
            self.bytes.to_vec()
        }

        fn into_bytes(self) -> Vec<u8> {
            self.calls.borrow_mut().push("into_bytes");
            self.bytes.to_vec()
        }

        fn try_borrow_str(&self) -> Result<&str, crate::Utf8Error> {
            self.calls.borrow_mut().push("try_borrow_str");
            std::str::from_utf8(self.bytes).map_err(crate::Utf8Error::from)
        }

        fn try_to_string(&self) -> Result<String, crate::Utf8Error> {
            self.calls.borrow_mut().push("try_to_string");
            std::str::from_utf8(self.bytes)
                .map(str::to_owned)
                .map_err(crate::Utf8Error::from)
        }

        fn to_string_lossy(&self) -> Cow<'_, str> {
            self.calls.borrow_mut().push("to_string_lossy");
            String::from_utf8_lossy(self.bytes)
        }
    }

    #[test]
    fn as_str_boxed_string_matches_bytes_and_deref_through_generic_bound() {
        fn borrow<T: AsStr + ?Sized>(value: &T) -> &str {
            value.as_str()
        }

        let storage = Box::new(String::from("étext"));
        let value = borrow(&storage);
        assert_eq!(value, "étext");
        assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        let target = AsStr::as_str(std::ops::Deref::deref(&storage));
        assert_eq!(target, value);
        assert!(std::ptr::eq(value, target));
    }

    #[test]
    fn as_str_boxed_str_matches_bytes_and_deref() {
        let storage = Box::<str>::from("étext");
        let value = AsStr::as_str(&storage);
        assert_eq!(value, "étext");
        assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        let target = AsStr::as_str(std::ops::Deref::deref(&storage));
        assert_eq!(target, value);
        assert!(std::ptr::eq(value, target));
    }

    #[test]
    fn as_bytes_box_vec_exposes_stable_contents() {
        for input in [
            b"".as_slice(),
            b"text",
            "é说明".as_bytes(),
            b"\0e\xcc\x81",
            b"ok\xff",
            b"ok\xe2\x82",
            b"\xc0\x80",
            b"\xed\xa0\x80",
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(source);
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_box_vec_matches_deref() {
        for input in [
            b"".as_slice(),
            b"text",
            "é说明".as_bytes(),
            b"\0e\xcc\x81",
            b"ok\xff",
            b"ok\xe2\x82",
            b"\xc0\x80",
            b"\xed\xa0\x80",
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(source);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_nested_exposes_stable_contents() {
        for input in [
            b"".as_slice(),
            b"text",
            "é说明".as_bytes(),
            b"\0e\xcc\x81",
            b"ok\xff",
            b"ok\xe2\x82",
            b"\xc0\x80",
            b"\xed\xa0\x80",
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_nested_matches_deref() {
        for input in [
            b"".as_slice(),
            b"text",
            "é说明".as_bytes(),
            b"\0e\xcc\x81",
            b"ok\xff",
            b"ok\xe2\x82",
            b"\xc0\x80",
            b"\xed\xa0\x80",
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_boxed_slice_matches_as_ref() {
        for input in [b"".as_slice(), b"a\0\xffz", "é说明".as_bytes()] {
            let storage = Box::<[u8]>::from(input);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsRef::<[u8]>::as_ref(&storage);
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_boxed_slice_matches_deref() {
        for input in [b"".as_slice(), b"a\0\xffz", "é说明".as_bytes()] {
            let storage = Box::<[u8]>::from(input);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_boxed_slice_reflects_as_mut_edits() {
        let mut storage = Box::<[u8]>::from(b"text".as_slice());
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
    fn to_bytes_box_vec_returns_an_independent_copy() {
        for input in [
            b"".as_slice(),
            b"text",
            "é说明".as_bytes(),
            b"\0e\xcc\x81",
            b"ok\xff",
            b"ok\xe2\x82",
            b"\xc0\x80",
            b"\xed\xa0\x80",
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(source);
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
    fn to_bytes_nested_returns_an_independent_copy() {
        for input in [
            b"".as_slice(),
            b"text",
            "é说明".as_bytes(),
            b"\0e\xcc\x81",
            b"ok\xff",
            b"ok\xe2\x82",
            b"\xc0\x80",
            b"\xed\xa0\x80",
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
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
    fn into_bytes_box_vec_reuses_buffer() {
        for input in [
            b"".as_slice(),
            b"text",
            "é说明".as_bytes(),
            b"\0e\xcc\x81",
            b"ok\xff",
            b"ok\xe2\x82",
            b"\xc0\x80",
            b"\xed\xa0\x80",
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let source_capacity = source.capacity();
            let storage = Box::new(source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = source_capacity;
            let bytes = AsBytes::into_bytes(storage);
            assert_eq!(bytes, input);
            assert_eq!(bytes.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(bytes.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_bytes_nested_reuses_buffer() {
        for input in [
            b"".as_slice(),
            b"text",
            "é说明".as_bytes(),
            b"\0e\xcc\x81",
            b"ok\xff",
            b"ok\xe2\x82",
            b"\xc0\x80",
            b"\xed\xa0\x80",
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let source_capacity = source.capacity();
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = source_capacity;
            let bytes = AsBytes::into_bytes(storage);
            assert_eq!(bytes, input);
            assert_eq!(bytes.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(bytes.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_bytes_box_io_slice_copies_current_view() {
        let mut view = IoSlice::new(b"prefixtext");
        view.advance(6);
        let storage = Box::new(view);
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn into_bytes_box_io_slice_mut_copies_current_view() {
        let mut source = *b"prefixtext";
        let mut view = IoSliceMut::new(&mut source);
        view.advance(6);
        let storage = Box::new(view);
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        assert_ne!(value.as_ptr(), address);
        assert_eq!(&source, b"prefixtext");
    }

    #[test]
    fn into_bytes_box_c_string_reuses_buffer_without_nul() {
        let storage = Box::new(std::ffi::CString::new(b"text".as_slice()).unwrap());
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
    fn into_bytes_boxed_array_reuses_allocation() {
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
    fn try_borrow_str_box_vec_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(source);
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_borrow_str_box_vec_reports_invalid_utf8() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(source);
            let error = AsBytes::try_borrow_str(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_borrow_str_nested_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_borrow_str_nested_reports_invalid_utf8() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
            let error = AsBytes::try_borrow_str(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_borrow_str_box_forwards_text_override() {
        let input = "étext".as_bytes();
        let calls = RefCell::new(Vec::new());
        let storage = Box::new(RecordingStorage {
            bytes: input,
            calls: &calls,
        });
        let value = AsBytes::try_borrow_str(&storage).unwrap();
        assert_eq!(*calls.borrow(), ["try_borrow_str"]);
        assert_eq!(value, "étext");
    }

    #[test]
    fn try_to_string_box_vec_copies_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(source);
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
    fn try_to_string_box_vec_reports_invalid_utf8_without_changing_storage() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(source);
            let error = AsBytes::try_to_string(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_to_string_nested_copies_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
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
    fn try_to_string_nested_reports_invalid_utf8_without_changing_storage() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
            let error = AsBytes::try_to_string(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_to_string_box_calls_only_inner_override() {
        let input = "étext".as_bytes();
        let calls = RefCell::new(Vec::new());
        let storage = Box::new(RecordingStorage {
            bytes: input,
            calls: &calls,
        });
        let value = AsBytes::try_to_string(&storage).unwrap();
        assert_eq!(*calls.borrow(), ["try_to_string"]);
        assert_eq!(value, "étext");
    }

    #[test]
    fn to_string_lossy_box_vec_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(source);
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
    fn to_string_lossy_box_vec_owns_replacement_text() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(source);
            let value = AsBytes::to_string_lossy(&storage);
            assert!(matches!(value, Cow::Owned(_)));
            assert_eq!(value, expected);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn to_string_lossy_nested_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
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
    fn to_string_lossy_nested_owns_replacement_text() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
            let value = AsBytes::to_string_lossy(&storage);
            assert!(matches!(value, Cow::Owned(_)));
            assert_eq!(value, expected);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn to_string_lossy_box_forwards_text_override() {
        let input = "étext".as_bytes();
        let calls = RefCell::new(Vec::new());
        let storage = Box::new(RecordingStorage {
            bytes: input,
            calls: &calls,
        });
        let value = AsBytes::to_string_lossy(&storage);
        assert_eq!(*calls.borrow(), ["to_string_lossy"]);
        assert_eq!(value, "étext");
    }

    #[test]
    fn try_into_string_box_vec_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let source_capacity = source.capacity();
            let storage = Box::new(source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = source_capacity;
            let value = AsBytes::try_into_string(storage).unwrap();
            assert_eq!(value, expected);
            assert_eq!(value.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_box_vec_error_keeps_buffer() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let source_capacity = source.capacity();
            let storage = Box::new(source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = source_capacity;
            let error = AsBytes::try_into_string(storage).unwrap_err();
            assert_eq!(error.utf8_error().valid_up_to(), valid_up_to);
            assert_eq!(error.utf8_error().error_len(), error_len);
            let bytes = error.into_inner();
            assert_eq!(AsBytes::as_bytes(&bytes), input);
            assert_eq!(bytes.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(AsBytes::as_bytes(&bytes).as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_nested_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let source_capacity = source.capacity();
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = source_capacity;
            let value = AsBytes::try_into_string(storage).unwrap();
            assert_eq!(value, expected);
            assert_eq!(value.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_nested_error_keeps_buffer() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let source_capacity = source.capacity();
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = source_capacity;
            let error = AsBytes::try_into_string(storage).unwrap_err();
            assert_eq!(error.utf8_error().valid_up_to(), valid_up_to);
            assert_eq!(error.utf8_error().error_len(), error_len);
            let bytes = error.into_inner();
            assert_eq!(AsBytes::as_bytes(&bytes), input);
            assert_eq!(bytes.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(AsBytes::as_bytes(&bytes).as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_box_forwards_text_override() {
        let input = "étext".as_bytes();
        let calls = RefCell::new(Vec::new());
        let storage = Box::new(RecordingStorage {
            bytes: input,
            calls: &calls,
        });
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(*calls.borrow(), ["try_borrow_str", "into_bytes"]);
        assert_eq!(value, "étext");
    }

    #[test]
    fn try_into_string_box_returns_original_without_byte_conversion() {
        let input = b"ok\xff";
        let calls = RefCell::new(Vec::new());
        let storage = Box::new(RecordingStorage {
            bytes: input,
            calls: &calls,
        });
        let address = input.as_ptr();
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(*calls.borrow(), ["try_borrow_str"]);
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        let recovered = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&recovered), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&recovered).as_ptr(), address);
    }

    #[test]
    fn try_into_string_box_io_slice_copies_current_view() {
        let mut view = IoSlice::new(b"prefixtext");
        view.advance(6);
        let storage = Box::new(view);
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn try_into_string_box_io_slice_mut_copies_current_view() {
        let mut source = *b"prefixtext";
        let mut view = IoSliceMut::new(&mut source);
        view.advance(6);
        let storage = Box::new(view);
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
        assert_eq!(&source, b"prefixtext");
    }

    #[test]
    fn try_into_string_box_c_string_reuses_buffer_without_nul() {
        let storage = Box::new(std::ffi::CString::new(b"text".as_slice()).unwrap());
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
    fn try_into_string_boxed_array_reuses_allocation() {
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
    fn try_into_string_box_c_string_error_preserves_c_string() {
        let storage = Box::new(std::ffi::CString::new(b"ok\xff".as_slice()).unwrap());
        let address = AsBytes::as_bytes(&storage).as_ptr();

        let storage_address = std::ptr::from_ref(&*storage);
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(value.as_bytes_with_nul().last(), Some(&0));
        assert_eq!(
            value.as_bytes_with_nul().len(),
            AsBytes::as_bytes(&value).len() + 1
        );
        assert_eq!(std::ptr::from_ref(&*value), storage_address);
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn try_into_string_boxed_array_error_keeps_allocation() {
        let storage = Box::new(*b"ok\xff");
        let address = AsBytes::as_bytes(&storage).as_ptr();

        let storage_address = std::ptr::from_ref(&*storage);
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(std::ptr::from_ref(&*value), storage_address);
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn into_string_lossy_box_vec_valid_utf8_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let source_capacity = source.capacity();
            let storage = Box::new(source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = source_capacity;
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
            assert_eq!(value.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_string_lossy_box_vec_replaces_invalid_utf8() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(source);
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
        }
    }

    #[test]
    fn into_string_lossy_nested_valid_utf8_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let source_capacity = source.capacity();
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = source_capacity;
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
            assert_eq!(value.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_string_lossy_nested_replaces_invalid_utf8() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Box::new(Rc::new(Arc::new(Box::new(source))));
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
        }
    }

    #[test]
    fn into_string_lossy_box_forwards_text_override() {
        let input = "étext".as_bytes();
        let calls = RefCell::new(Vec::new());
        let storage = Box::new(RecordingStorage {
            bytes: input,
            calls: &calls,
        });
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(*calls.borrow(), ["to_string_lossy", "into_bytes"]);
        assert_eq!(value, "étext");
    }

    #[test]
    fn into_string_lossy_box_does_not_make_an_intermediate_copy() {
        let input = b"a\xffb";
        let calls = RefCell::new(Vec::new());
        let storage = Box::new(RecordingStorage {
            bytes: input,
            calls: &calls,
        });
        assert_eq!(AsBytes::into_string_lossy(storage), "a�b");
        assert_eq!(*calls.borrow(), ["to_string_lossy"]);
    }

    #[test]
    fn into_string_lossy_box_c_string_reuses_buffer_without_nul() {
        let storage = Box::new(std::ffi::CString::new(b"text".as_slice()).unwrap());
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = 5;
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn into_string_lossy_boxed_array_reuses_allocation() {
        let storage = Box::new(*b"text");
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = 4;
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn box_into_bytes_vec_reuses_buffer() {
        let mut source = Vec::with_capacity(32);
        source.extend_from_slice(b"text");
        let source_capacity = source.capacity();
        let storage = Box::new(source);
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = source_capacity;
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn box_into_string_vec_reuses_buffer() {
        let mut source = Vec::with_capacity(32);
        source.extend_from_slice(b"text");
        let source_capacity = source.capacity();
        let storage = Box::new(source);
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = source_capacity;
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn box_into_string_vec_error_keeps_buffer() {
        let mut source = Vec::with_capacity(32);
        source.extend_from_slice(b"ok\xff");
        let source_capacity = source.capacity();
        let storage = Box::new(source);
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = source_capacity;
        let storage_address = std::ptr::from_ref(&*storage);
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(std::ptr::from_ref(&*value), storage_address);
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        if capacity != 0 {
            assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }
    #[test]
    fn into_string_boxed_string_reuses_buffer_and_capacity() {
        let mut source = String::with_capacity(64);
        source.push_str("étext");
        let address = source.as_ptr();
        let capacity = source.capacity();
        let storage = Box::new(source);
        let value = AsStr::into_string(storage);
        assert_eq!(value, "étext");
        assert_eq!(value.as_ptr(), address);
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn try_into_string_boxed_string_reuses_buffer_through_as_bytes_bound() {
        fn convert<T: AsBytes>(value: T) -> Result<String, crate::FromUtf8Error<T>> {
            value.try_into_string()
        }

        let mut source = String::with_capacity(64);
        source.push_str("étext");
        let address = source.as_ptr();
        let capacity = source.capacity();
        let value = convert(Box::new(source)).unwrap();
        assert_eq!(value, "étext");
        assert_eq!(value.as_ptr(), address);
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn into_string_box_str_reuses_allocation() {
        let storage = Box::<str>::from("étext");
        let address = storage.as_ptr();
        let value = AsStr::into_string(storage);
        assert_eq!(value, "étext");
        assert_eq!(value.as_ptr(), address);
        assert_eq!(value.capacity(), "étext".len());
    }

    #[test]
    fn into_string_nested_owned_cow_str_reuses_inner_buffer() {
        let mut source = String::with_capacity(64);
        source.push_str("étext");
        let address = source.as_ptr();
        let capacity = source.capacity();
        let cow: Cow<'_, str> = Cow::Owned(source);
        let storage = Box::new(Rc::new(Arc::new(cow)));
        let value = AsStr::into_string(storage);
        assert_eq!(value, "étext");
        assert_eq!(value.as_ptr(), address);
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn into_string_nested_shared_string_copies() {
        let source = Arc::new(String::from("étext"));
        let storage = Box::new(Rc::new(Arc::clone(&source)));
        let value = AsStr::into_string(storage);
        assert_eq!(value, "étext");
        assert_ne!(value.as_ptr(), source.as_ptr());
        assert_eq!(&*source, "étext");
        assert_eq!(Arc::strong_count(&source), 1);
    }

    #[test]
    fn borrow_box_slice_exposes_same_slice() {
        let source: Box<[u8]> = Box::from(b"a\xff".as_slice());
        let borrowed: &[u8] = std::borrow::Borrow::borrow(&source);
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
        assert_eq!(AsBytes::as_bytes(borrowed), b"a\xff");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&source),
            AsBytes::as_bytes(borrowed)
        ));
    }

    #[test]
    fn borrow_box_str_exposes_same_slice() {
        let source: Box<str> = Box::from("étext");
        let borrowed: &str = std::borrow::Borrow::borrow(&source);
        assert_eq!(AsBytes::as_bytes(&source), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(borrowed), "étext".as_bytes());
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&source),
            AsBytes::as_bytes(borrowed)
        ));
        assert_eq!(crate::AsStr::as_str(borrowed), "étext");
        assert!(std::ptr::eq(
            crate::AsStr::as_str(&source),
            crate::AsStr::as_str(borrowed)
        ));
    }

    #[test]
    fn to_owned_box_slice_preserves_contents() {
        let source: Box<[u8]> = Box::from(b"a\xff".as_slice());
        let owned: Box<[u8]> = ToOwned::to_owned(&source);
        assert_eq!(AsBytes::as_bytes(&owned), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }

    #[test]
    fn to_owned_box_str_preserves_contents() {
        let source: Box<str> = Box::from("étext");
        let owned: Box<str> = ToOwned::to_owned(&source);
        assert_eq!(AsBytes::as_bytes(&owned), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(&source), "étext".as_bytes());
        assert_eq!(crate::AsStr::as_str(&owned), "étext");
    }

    #[test]
    fn clone_into_box_slice_replaces_contents() {
        let source: Box<[u8]> = Box::from(b"a\xff".as_slice());
        let mut target: Box<[u8]> = Box::from(b"old".as_slice());
        ToOwned::clone_into(&source, &mut target);
        assert_eq!(AsBytes::as_bytes(&target), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }

    #[test]
    fn clone_into_box_str_replaces_contents() {
        let source: Box<str> = Box::from("étext");
        let mut target: Box<str> = Box::from("old");
        ToOwned::clone_into(&source, &mut target);
        assert_eq!(AsBytes::as_bytes(&target), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(&source), "étext".as_bytes());
        assert_eq!(crate::AsStr::as_str(&target), "étext");
    }
}
