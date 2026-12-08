use std::borrow::Cow;

use crate::impls::pointer::impl_as_bytes_for_pointer;

impl_as_bytes_for_pointer!(
    /// Borrows the referenced value's current bytes.
    ///
    /// Changes made through the mutable reference are visible to subsequent
    /// conversions. Consuming the reference leaves the value in place;
    /// owned byte and string results copy its contents.
    /// UTF-8 validation follows `T`'s string conversions.
    &mut T {
        #[inline]
        fn into_bytes(self) -> Vec<u8> {
            T::to_bytes(self)
        }
    }
);

/// Borrows the referenced text without checking UTF-8. Consuming the
/// reference copies the text, leaving the referenced value unchanged.
impl<T: crate::AsStr + ?Sized> crate::AsStr for &mut T {
    #[inline]
    fn as_str(&self) -> &str {
        T::as_str(&**self)
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::cell::RefCell;

    use crate::{AsBytes, AsStr};

    // Records dispatch only; each test asserts its own expected calls.
    struct RecordingStorage<'a> {
        bytes: &'a [u8],
        calls: &'a RefCell<Vec<&'static str>>,
    }

    impl crate::Sealed for RecordingStorage<'_> {}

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
    fn as_str_reference_mut_matches_bytes_and_deref() {
        let mut source = String::from("étext");
        let storage = &mut source;
        let value = AsStr::as_str(&storage);
        assert_eq!(value, "étext");
        assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        let target = AsStr::as_str(std::ops::Deref::deref(&storage));
        assert_eq!(target, value);
        assert!(std::ptr::eq(value, target));
    }

    #[test]
    fn as_bytes_mutable_reference_exposes_stable_contents() {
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
            let mut source = input.to_vec();
            let storage = &mut source;
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_mutable_reference_matches_as_ref() {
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
            let mut source = input.to_vec();
            let storage = &mut source;
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsRef::<[u8]>::as_ref(&storage);
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_mutable_reference_matches_deref() {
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
            let mut source = input.to_vec();
            let storage = &mut source;
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_mutable_reference_reflects_as_mut_edits() {
        let input = *b"text";
        let mut source = input.to_vec();
        let mut storage = &mut source;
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
    fn as_bytes_mutable_str_reference_exposes_stable_contents() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = expected.to_owned();
            let storage = source.as_mut_str();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_mutable_str_reference_matches_as_ref() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = expected.to_owned();
            let storage = source.as_mut_str();
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsRef::<[u8]>::as_ref(&storage);
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_mutable_str_reference_matches_deref() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = expected.to_owned();
            let storage = source.as_mut_str();
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn to_bytes_mutable_reference_returns_an_independent_copy() {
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
            let mut source = input.to_vec();
            let storage = &mut source;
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
    fn to_bytes_mutable_str_reference_returns_an_independent_copy() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = expected.to_owned();
            let storage = source.as_mut_str();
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
    fn into_bytes_mutable_reference_copies_storage() {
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
            let mut source = input.to_vec();
            let storage = &mut source;
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let bytes = AsBytes::into_bytes(storage);
            assert_eq!(bytes, input);
            if !input.is_empty() {
                assert_ne!(bytes.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_bytes_mutable_str_reference_copies_storage() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = expected.to_owned();
            let storage = source.as_mut_str();
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let bytes = AsBytes::into_bytes(storage);
            assert_eq!(bytes, input);
            if !input.is_empty() {
                assert_ne!(bytes.as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_borrow_str_mutable_reference_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = input.to_vec();
            let storage = &mut source;
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_borrow_str_mutable_reference_reports_invalid_utf8() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = input.to_vec();
            let storage = &mut source;
            let error = AsBytes::try_borrow_str(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_borrow_str_mutable_str_reference_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut source = expected.to_owned();
            let storage = source.as_mut_str();
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_borrow_str_mutable_reference_forwards_text_override() {
        let input = "étext".as_bytes();
        let calls = RefCell::new(Vec::new());
        let mut source = RecordingStorage {
            bytes: input,
            calls: &calls,
        };
        let storage = &mut source;
        let value = AsBytes::try_borrow_str(&storage).unwrap();
        assert_eq!(*calls.borrow(), ["try_borrow_str"]);
        assert_eq!(value, "étext");
    }

    #[test]
    fn try_to_string_mutable_reference_copies_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = input.to_vec();
            let storage = &mut source;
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
    fn try_to_string_mutable_reference_reports_invalid_utf8_without_changing_storage() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = input.to_vec();
            let storage = &mut source;
            let error = AsBytes::try_to_string(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_to_string_mutable_str_reference_copies_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = expected.to_owned();
            let storage = source.as_mut_str();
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
    fn try_to_string_mutable_reference_calls_only_inner_override() {
        let input = "étext".as_bytes();
        let calls = RefCell::new(Vec::new());
        let mut source = RecordingStorage {
            bytes: input,
            calls: &calls,
        };
        let storage = &mut source;
        let value = AsBytes::try_to_string(&storage).unwrap();
        assert_eq!(*calls.borrow(), ["try_to_string"]);
        assert_eq!(value, "étext");
    }

    #[test]
    fn to_string_lossy_mutable_reference_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = input.to_vec();
            let storage = &mut source;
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
    fn to_string_lossy_mutable_reference_owns_replacement_text() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let mut source = input.to_vec();
            let storage = &mut source;
            let value = AsBytes::to_string_lossy(&storage);
            assert!(matches!(value, Cow::Owned(_)));
            assert_eq!(value, expected);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn to_string_lossy_mutable_str_reference_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut source = expected.to_owned();
            let storage = source.as_mut_str();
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
    fn to_string_lossy_mutable_reference_forwards_text_override() {
        let input = "étext".as_bytes();
        let calls = RefCell::new(Vec::new());
        let mut source = RecordingStorage {
            bytes: input,
            calls: &calls,
        };
        let storage = &mut source;
        let value = AsBytes::to_string_lossy(&storage);
        assert_eq!(*calls.borrow(), ["to_string_lossy"]);
        assert_eq!(value, "étext");
    }

    #[test]
    fn try_into_string_mutable_reference_copies_storage() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = input.to_vec();
            let storage = &mut source;
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::try_into_string(storage).unwrap();
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_mutable_reference_error_returns_original() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = input.to_vec();
            let storage = &mut source;
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let error = AsBytes::try_into_string(storage).unwrap_err();
            assert_eq!(error.utf8_error().valid_up_to(), valid_up_to);
            assert_eq!(error.utf8_error().error_len(), error_len);
            let bytes = error.into_inner();
            assert_eq!(AsBytes::as_bytes(&bytes), input);
            if !input.is_empty() {
                assert_eq!(AsBytes::as_bytes(&bytes).as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_mutable_str_reference_copies_storage() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = expected.to_owned();
            let storage = source.as_mut_str();
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::try_into_string(storage).unwrap();
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_mutable_reference_can_be_repaired_and_retried() {
        let mut source = *b"ok\xff";
        let storage: &mut [u8] = &mut source;
        let address = storage.as_ptr();

        let error = AsBytes::try_into_string(storage).unwrap_err();
        let recovered: &mut [u8] = error.into_inner();
        assert_eq!(recovered.as_ptr(), address);
        assert_eq!(recovered, b"ok\xff");
        recovered[2] = b'!';

        assert_eq!(AsBytes::try_into_string(recovered).unwrap(), "ok!");
        assert_eq!(&source, b"ok!");
    }

    #[test]
    fn try_into_string_mutable_reference_forwards_text_override() {
        let input = "étext".as_bytes();
        let calls = RefCell::new(Vec::new());
        let mut source = RecordingStorage {
            bytes: input,
            calls: &calls,
        };
        let storage = &mut source;
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(*calls.borrow(), ["try_borrow_str", "to_bytes"]);
        assert_eq!(value, "étext");
    }

    #[test]
    fn try_into_string_mutable_reference_returns_original_without_byte_conversion() {
        let input = b"ok\xff";
        let calls = RefCell::new(Vec::new());
        let mut source = RecordingStorage {
            bytes: input,
            calls: &calls,
        };
        let storage = &mut source;
        let address = input.as_ptr();
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(*calls.borrow(), ["try_borrow_str"]);
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        let recovered = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&recovered), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&recovered).as_ptr(), address);
    }

    #[test]
    fn into_string_lossy_mutable_reference_valid_utf8_copies_storage() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = input.to_vec();
            let storage = &mut source;
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_string_lossy_mutable_reference_replaces_invalid_utf8() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let mut source = input.to_vec();
            let storage = &mut source;
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
        }
    }

    #[test]
    fn into_string_lossy_mutable_str_reference_valid_utf8_copies_storage() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = expected.to_owned();
            let storage = source.as_mut_str();
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_string_lossy_mutable_reference_forwards_text_override() {
        let input = "étext".as_bytes();
        let calls = RefCell::new(Vec::new());
        let mut source = RecordingStorage {
            bytes: input,
            calls: &calls,
        };
        let storage = &mut source;
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(*calls.borrow(), ["to_string_lossy", "to_bytes"]);
        assert_eq!(value, "étext");
    }

    #[test]
    fn into_string_lossy_mutable_reference_does_not_make_an_intermediate_copy() {
        let input = b"a\xffb";
        let calls = RefCell::new(Vec::new());
        let mut source = RecordingStorage {
            bytes: input,
            calls: &calls,
        };
        let storage = &mut source;
        assert_eq!(AsBytes::into_string_lossy(storage), "a�b");
        assert_eq!(*calls.borrow(), ["to_string_lossy"]);
    }

    #[test]
    fn into_string_mutable_str_reference_copies_storage() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = expected.to_owned();
            let storage = source.as_mut_str();
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsStr::into_string(storage);
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }
    #[test]
    fn into_string_reference_mut_copies_the_referenced_string() {
        let mut source = String::from("étext");
        let storage = &mut source;
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsStr::into_string(storage);
        assert_eq!(value, "étext");
        assert_ne!(value.as_ptr(), address);
        assert_eq!(source, "étext");
    }

    #[test]
    fn borrow_mut_byte_reference_exposes_same_slice() {
        let mut buffer = b"a\xff".to_vec();
        let source: &mut [u8] = &mut buffer;
        let borrowed: &[u8] = std::borrow::Borrow::borrow(&source);
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
        assert_eq!(AsBytes::as_bytes(borrowed), b"a\xff");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&source),
            AsBytes::as_bytes(borrowed)
        ));
    }

    #[test]
    fn borrow_mut_str_reference_exposes_same_slice() {
        let mut buffer = String::from("étext");
        let source: &mut str = &mut buffer;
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
}
