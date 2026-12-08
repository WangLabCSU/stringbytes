use ::bytes::BytesMut;
use std::borrow::Cow;

use crate::impls::{impl_as_bytes, impl_sealed_for_sized};

impl_as_bytes!(
    /// Borrows the bytes in the buffer's current view.
    ///
    /// [`into_bytes`](crate::AsBytes::into_bytes) uses the buffer's conversion to
    /// [`Vec<u8>`], reusing its allocation when it is no longer shared.
    /// A split buffer is copied while another view shares its allocation.
    /// Reusing an allocation may move the bytes back to its beginning.
    ///
    /// Checked and lossy string conversions validate UTF-8.
    BytesMut {
        /// Borrows the bytes in the buffer's current view.
        #[inline]
        fn as_bytes(&self) -> &[u8] {
            self.as_ref()
        }

        /// Converts the current view using [`Vec::from`].
        ///
        /// An unshared allocation is reused; bytes may move within it.
        #[inline]
        fn into_bytes(self) -> Vec<u8> {
            // Split buffers may still share an allocation. Vec::from handles
            // that sharing and any offset into the original buffer.
            Vec::from(self)
        }
    }
);

impl_sealed_for_sized!(BytesMut);

/// Converts to an owned byte buffer using [`AsBytes::into_bytes`](crate::AsBytes::into_bytes).
impl crate::IntoCow for BytesMut {
    type Borrowed = [u8];

    /// Transfers the buffer where possible, following
    /// [`AsBytes::into_bytes`](crate::AsBytes::into_bytes).
    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, [u8]>
    where
        Self: 'a,
    {
        Cow::Owned(crate::AsBytes::into_bytes(self))
    }
}

/// Borrows the referenced contents without copying.
impl crate::IntoCow for &BytesMut {
    type Borrowed = [u8];

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(crate::AsBytes::as_bytes(self))
    }
}

/// Borrows the referenced contents without copying.
impl crate::IntoCow for &mut BytesMut {
    type Borrowed = [u8];

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(crate::AsBytes::as_bytes(self))
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::rc::Rc;
    use std::sync::Arc;

    use ::bytes::BytesMut;

    use crate::{AsBytes, IntoCow};

    #[test]
    fn as_bytes_bytes_mut_exposes_stable_contents() {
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
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_bytes_mut_stays_stable_when_shared_view_is_modified() {
        let mut storage = BytesMut::from(b"headtail".as_slice());
        let mut tail = storage.split_off(4);
        let bytes = AsBytes::as_bytes(&storage);
        assert_eq!(bytes, b"head");

        tail.copy_from_slice(b"a\0\xffz");
        assert_eq!(AsBytes::as_bytes(&tail), b"a\0\xffz");
        assert_eq!(AsBytes::as_bytes(&storage), b"head");
        assert!(std::ptr::eq(bytes, AsBytes::as_bytes(&storage)));

        drop(tail);
        assert_eq!(AsBytes::as_bytes(&storage), b"head");
        assert!(std::ptr::eq(bytes, AsBytes::as_bytes(&storage)));
    }

    #[test]
    fn as_bytes_bytes_mut_matches_as_ref() {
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
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsRef::<[u8]>::as_ref(&storage);
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_bytes_mut_matches_deref() {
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
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_bytes_mut_reflects_as_mut_edits() {
        let input = *b"text";
        let mut storage = BytesMut::with_capacity(input.len() + 32);
        storage.extend_from_slice(&input);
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
    fn to_bytes_bytes_mut_returns_an_independent_copy() {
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
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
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
    fn into_bytes_bytes_mut_reuses_buffer() {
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
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = storage.capacity();
            let bytes = AsBytes::into_bytes(storage);
            assert_eq!(bytes, input);
            assert_eq!(bytes.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(bytes.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_bytes_empty_bytes_mut_without_capacity() {
        let storage = BytesMut::new();
        let capacity = 0;
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"");
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn into_bytes_split_bytes_mut_copies() {
        let mut owner = BytesMut::from(b"text".as_slice());
        owner.extend_from_slice(b"tail");
        let storage = owner.split_to(b"text".len());
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        assert_ne!(value.as_ptr(), address);
        assert_eq!(&owner[..], b"tail");
    }

    #[test]
    fn into_bytes_bytes_mut_compacts_unique_slice_into_original_allocation() {
        let mut original = BytesMut::with_capacity(64);
        original.extend_from_slice(b"prefix");
        original.extend_from_slice(b"text");
        let address = original.as_ptr();
        let capacity = original.capacity();
        let prefix = original.split_to(6);
        let storage = original;
        assert_ne!(storage.as_ptr(), address);
        drop(prefix);
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        assert_eq!(value.as_ptr(), address);
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn into_cow_shared_reference_borrows_contents() {
        let source = BytesMut::from(b"a\xff".as_slice());
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, [u8]> = IntoCow::into_cow(&source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_mutable_reference_borrows_contents() {
        let mut source = BytesMut::from(b"a\xff".as_slice());
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, [u8]> = IntoCow::into_cow(&mut source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_unique_buffer_reuses_allocation() {
        let source = b"a\xff".to_vec();
        let storage = BytesMut::from(source.as_slice());
        let address = storage.as_ptr();
        let value: Cow<'_, [u8]> = IntoCow::into_cow(storage);
        assert!(matches!(value, Cow::Owned(_)));
        assert_eq!(value.as_ref(), b"a\xff");
        assert_eq!(value.as_ptr(), address);
    }

    #[test]
    fn try_borrow_str_bytes_mut_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_borrow_str_bytes_mut_reports_invalid_utf8() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
            let error = AsBytes::try_borrow_str(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_to_string_bytes_mut_copies_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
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
    fn try_to_string_bytes_mut_reports_invalid_utf8_without_changing_storage() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
            let error = AsBytes::try_to_string(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn to_string_lossy_bytes_mut_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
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
    fn to_string_lossy_bytes_mut_owns_replacement_text() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
            let value = AsBytes::to_string_lossy(&storage);
            assert!(matches!(value, Cow::Owned(_)));
            assert_eq!(value, expected);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_into_string_bytes_mut_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = storage.capacity();
            let value = AsBytes::try_into_string(storage).unwrap();
            assert_eq!(value, expected);
            assert_eq!(value.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_bytes_mut_error_keeps_buffer() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = storage.capacity();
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
    fn try_into_string_empty_bytes_mut_without_capacity() {
        let storage = BytesMut::new();
        let capacity = 0;
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "");
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn try_into_string_split_bytes_mut_copies() {
        let mut owner = BytesMut::from(b"text".as_slice());
        owner.extend_from_slice(b"tail");
        let storage = owner.split_to(b"text".len());
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
        assert_eq!(&owner[..], b"tail");
    }

    #[test]
    fn try_into_string_bytes_mut_compacts_unique_slice_into_original_allocation() {
        let mut original = BytesMut::with_capacity(64);
        original.extend_from_slice(b"prefix");
        original.extend_from_slice(b"text");
        let address = original.as_ptr();
        let capacity = original.capacity();
        let prefix = original.split_to(6);
        let storage = original;
        assert_ne!(storage.as_ptr(), address);
        drop(prefix);
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        assert_eq!(value.as_ptr(), address);
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn try_into_string_split_bytes_mut_error_returns_original() {
        let mut owner = BytesMut::from(b"ok\xff".as_slice());
        owner.extend_from_slice(b"tail");
        let storage = owner.split_to(b"ok\xff".len());
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
        assert_eq!(&owner[..], b"tail");
    }

    #[test]
    fn try_into_string_bytes_mut_error_preserves_slice_offset() {
        let mut original = BytesMut::with_capacity(64);
        original.extend_from_slice(b"prefix");
        original.extend_from_slice(b"ok\xff");
        let address = original.as_ptr();
        let prefix = original.split_to(6);
        let storage = original;
        assert_ne!(storage.as_ptr(), address);
        drop(prefix);
        let address = storage.as_ptr();
        let capacity = storage.capacity();
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn into_string_lossy_bytes_mut_valid_utf8_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = storage.capacity();
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
            assert_eq!(value.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_string_lossy_bytes_mut_replaces_invalid_utf8() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let mut storage = BytesMut::with_capacity(input.len() + 32);
            storage.extend_from_slice(input);
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
        }
    }

    #[test]
    fn into_string_lossy_empty_bytes_mut_without_capacity() {
        let storage = BytesMut::new();
        let capacity = 0;
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "");
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn into_string_lossy_split_bytes_mut_copies() {
        let mut owner = BytesMut::from(b"text".as_slice());
        owner.extend_from_slice(b"tail");
        let storage = owner.split_to(b"text".len());
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
        assert_eq!(&owner[..], b"tail");
    }

    #[test]
    fn into_string_lossy_bytes_mut_compacts_unique_slice_into_original_allocation() {
        let mut original = BytesMut::with_capacity(64);
        original.extend_from_slice(b"prefix");
        original.extend_from_slice(b"text");
        let address = original.as_ptr();
        let capacity = original.capacity();
        let prefix = original.split_to(6);
        let storage = original;
        assert_ne!(storage.as_ptr(), address);
        drop(prefix);
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "text");
        assert_eq!(value.as_ptr(), address);
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn box_into_bytes_bytes_mut_reuses_inner_buffer() {
        let storage: Box<BytesMut> = Box::new(BytesMut::from(b"text".as_slice()));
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
    fn rc_into_bytes_bytes_mut_reuses_inner_buffer() {
        let storage: Rc<BytesMut> = Rc::new(BytesMut::from(b"text".as_slice()));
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
    fn arc_into_bytes_bytes_mut_reuses_inner_buffer() {
        let storage: Arc<BytesMut> = Arc::new(BytesMut::from(b"text".as_slice()));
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
    fn box_into_string_bytes_mut_reuses_inner_buffer() {
        let storage: Box<BytesMut> = Box::new(BytesMut::from(b"text".as_slice()));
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
    fn rc_into_string_bytes_mut_reuses_inner_buffer() {
        let storage: Rc<BytesMut> = Rc::new(BytesMut::from(b"text".as_slice()));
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
    fn arc_into_string_bytes_mut_reuses_inner_buffer() {
        let storage: Arc<BytesMut> = Arc::new(BytesMut::from(b"text".as_slice()));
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
    fn borrow_split_bytes_mut_exposes_same_slice() {
        let mut storage = ::bytes::BytesMut::from(b"prefixa\xff".as_slice());
        let source = storage.split_off(6);
        let borrowed: &[u8] = std::borrow::Borrow::borrow(&source);
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
        assert_eq!(AsBytes::as_bytes(borrowed), b"a\xff");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&source),
            AsBytes::as_bytes(borrowed)
        ));
    }

    #[test]
    fn to_owned_split_bytes_mut_preserves_contents() {
        let mut storage = ::bytes::BytesMut::from(b"prefixa\xff".as_slice());
        let source = storage.split_off(6);
        let owned: ::bytes::BytesMut = ToOwned::to_owned(&source);
        assert_eq!(AsBytes::as_bytes(&owned), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }

    #[test]
    fn clone_into_split_bytes_mut_replaces_contents() {
        let mut storage = ::bytes::BytesMut::from(b"prefixa\xff".as_slice());
        let source = storage.split_off(6);
        let mut target: ::bytes::BytesMut = ::bytes::BytesMut::from(b"old".as_slice());
        ToOwned::clone_into(&source, &mut target);
        assert_eq!(AsBytes::as_bytes(&target), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }
}
