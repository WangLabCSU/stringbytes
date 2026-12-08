use std::io::IoSliceMut;

use crate::impls::impl_as_bytes;
use crate::Sealed;

impl_as_bytes!(
    /// Borrows the bytes in the current mutable I/O view.
    ///
    /// Edits through the view are reflected by [`as_bytes`](crate::AsBytes::as_bytes).
    /// After [`IoSliceMut::advance`], conversions use only the remaining bytes.
    /// Owned conversions copy this view, including when consuming a [`Box`],
    /// [`Rc`](std::rc::Rc), or [`Arc`](std::sync::Arc) containing the slice.
    ///
    /// Checked and lossy string conversions validate UTF-8.
    IoSliceMut<'_> {
        /// Borrows the remaining bytes of the mutable I/O view.
        #[inline]
        fn as_bytes(&self) -> &[u8] {
            self
        }
    }
);

impl Sealed for IoSliceMut<'_> {}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::io::IoSliceMut;

    use crate::AsBytes;

    #[test]
    fn as_bytes_io_slice_mut_exposes_stable_contents() {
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
            let storage = IoSliceMut::new(&mut source);
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_io_slice_mut_matches_deref() {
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
            let storage = IoSliceMut::new(&mut source);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_io_slice_mut_uses_advanced_view() {
        let mut source = *b"prefixtext";
        let mut storage = IoSliceMut::new(&mut source);
        storage.advance(6);
        let value = AsBytes::as_bytes(&storage);
        assert_eq!(value, b"text");
    }

    #[test]
    fn as_bytes_io_slice_mut_exhausted_view_is_empty() {
        let mut source = *b"prefixtext";
        let mut storage = IoSliceMut::new(&mut source);
        storage.advance(6);
        storage.advance(4);
        assert_eq!(AsBytes::as_bytes(&storage), b"");
    }

    #[test]
    fn as_bytes_io_slice_mut_reflects_edits_to_current_view() {
        let mut source = *b"prefixtext";
        let address = source[6..].as_ptr();
        {
            let mut storage = IoSliceMut::new(&mut source);
            storage.advance(6);
            storage.copy_from_slice(b"a\xffb\0");
            assert_eq!(AsBytes::as_bytes(&storage), b"a\xffb\0");
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
        assert_eq!(&source, b"prefixa\xffb\0");
    }

    #[test]
    fn to_bytes_io_slice_mut_returns_an_independent_copy() {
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
            let storage = IoSliceMut::new(&mut source);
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
    fn to_bytes_io_slice_mut_uses_advanced_view() {
        let mut source = *b"prefixtext";
        let mut storage = IoSliceMut::new(&mut source);
        storage.advance(6);
        let value = AsBytes::to_bytes(&storage);
        assert_eq!(value, b"text");
    }

    #[test]
    fn into_bytes_io_slice_mut_copies_storage() {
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
            let storage = IoSliceMut::new(&mut source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let bytes = AsBytes::into_bytes(storage);
            assert_eq!(bytes, input);
            if !input.is_empty() {
                assert_ne!(bytes.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_bytes_io_slice_mut_uses_advanced_view() {
        let mut source = *b"prefixtext";
        let mut storage = IoSliceMut::new(&mut source);
        storage.advance(6);
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        assert_eq!(&source, b"prefixtext");
    }

    #[test]
    fn try_borrow_str_io_slice_mut_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = input.to_vec();
            let storage = IoSliceMut::new(&mut source);
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_borrow_str_io_slice_mut_reports_invalid_utf8() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = input.to_vec();
            let storage = IoSliceMut::new(&mut source);
            let error = AsBytes::try_borrow_str(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_borrow_str_io_slice_mut_uses_advanced_view() {
        let mut source = *b"prefixtext";
        let mut storage = IoSliceMut::new(&mut source);
        storage.advance(6);
        let value = AsBytes::try_borrow_str(&storage).unwrap();
        assert_eq!(value, "text");
    }

    #[test]
    fn try_borrow_str_io_slice_mut_rejects_view_starting_inside_utf8() {
        let mut source = "étext".as_bytes().to_vec();
        let mut storage = IoSliceMut::new(&mut source);
        storage.advance(1);
        let error = AsBytes::try_borrow_str(&storage).unwrap_err();
        assert_eq!(error.valid_up_to(), 0);
        assert_eq!(error.error_len(), Some(1));
    }

    #[test]
    fn try_to_string_io_slice_mut_copies_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = input.to_vec();
            let storage = IoSliceMut::new(&mut source);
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
    fn try_to_string_io_slice_mut_reports_invalid_utf8_without_changing_storage() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = input.to_vec();
            let storage = IoSliceMut::new(&mut source);
            let error = AsBytes::try_to_string(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_to_string_io_slice_mut_uses_advanced_view() {
        let mut source = *b"prefixtext";
        let mut storage = IoSliceMut::new(&mut source);
        storage.advance(6);
        let value = AsBytes::try_to_string(&storage).unwrap();
        assert_eq!(value, "text");
    }

    #[test]
    fn try_to_string_io_slice_mut_rejects_view_starting_inside_utf8() {
        let mut source = "étext".as_bytes().to_vec();
        let mut storage = IoSliceMut::new(&mut source);
        storage.advance(1);
        let error = AsBytes::try_to_string(&storage).unwrap_err();
        assert_eq!(error.valid_up_to(), 0);
        assert_eq!(error.error_len(), Some(1));
        assert_eq!(AsBytes::as_bytes(&storage), b"\xa9text");
    }

    #[test]
    fn to_string_lossy_io_slice_mut_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = input.to_vec();
            let storage = IoSliceMut::new(&mut source);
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
    fn to_string_lossy_io_slice_mut_owns_replacement_text() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let mut source = input.to_vec();
            let storage = IoSliceMut::new(&mut source);
            let value = AsBytes::to_string_lossy(&storage);
            assert!(matches!(value, Cow::Owned(_)));
            assert_eq!(value, expected);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn to_string_lossy_io_slice_mut_uses_advanced_view() {
        let mut source = *b"prefixtext";
        let mut storage = IoSliceMut::new(&mut source);
        storage.advance(6);
        let value = AsBytes::to_string_lossy(&storage);
        assert_eq!(value, "text");
    }

    #[test]
    fn try_into_string_io_slice_mut_copies_storage() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = input.to_vec();
            let storage = IoSliceMut::new(&mut source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::try_into_string(storage).unwrap();
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_io_slice_mut_error_returns_original() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = input.to_vec();
            let storage = IoSliceMut::new(&mut source);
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
    fn try_into_string_io_slice_mut_uses_advanced_view() {
        let mut source = *b"prefixtext";
        let mut storage = IoSliceMut::new(&mut source);
        storage.advance(6);
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        assert_eq!(&source, b"prefixtext");
    }

    #[test]
    fn try_into_string_io_slice_mut_can_repair_and_retry_advanced_view() {
        let mut source = *b"prefixok\xff";
        let mut storage = IoSliceMut::new(&mut source);
        storage.advance(6);
        let address = storage.as_ptr();

        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        let mut recovered: IoSliceMut<'_> = error.into_inner();
        assert_eq!(&*recovered, b"ok\xff");
        assert_eq!(recovered.as_ptr(), address);
        recovered[2] = b'!';

        assert_eq!(AsBytes::try_into_string(recovered).unwrap(), "ok!");
        assert_eq!(&source, b"prefixok!");
    }

    #[test]
    fn try_into_string_io_slice_mut_rejects_view_starting_inside_utf8() {
        let mut source = "étext".as_bytes().to_vec();
        let mut storage = IoSliceMut::new(&mut source);
        storage.advance(1);
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 0);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        assert_eq!(AsBytes::as_bytes(&error.into_inner()), b"\xa9text");
    }

    #[test]
    fn into_string_lossy_io_slice_mut_valid_utf8_copies_storage() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = input.to_vec();
            let storage = IoSliceMut::new(&mut source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_string_lossy_io_slice_mut_replaces_invalid_utf8() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let mut source = input.to_vec();
            let storage = IoSliceMut::new(&mut source);
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
        }
    }

    #[test]
    fn into_string_lossy_io_slice_mut_uses_advanced_view() {
        let mut source = *b"prefixtext";
        let mut storage = IoSliceMut::new(&mut source);
        storage.advance(6);
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "text");
        assert_eq!(&source, b"prefixtext");
    }

    #[test]
    fn borrow_advanced_io_slice_mut_exposes_same_slice() {
        let mut buffer = *b"prefixa\xff";
        let mut source = std::io::IoSliceMut::new(&mut buffer);
        source.advance(6);
        let borrowed: &std::io::IoSliceMut<'_> = std::borrow::Borrow::borrow(&source);
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
        assert_eq!(AsBytes::as_bytes(borrowed), b"a\xff");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&source),
            AsBytes::as_bytes(borrowed)
        ));
    }
}
