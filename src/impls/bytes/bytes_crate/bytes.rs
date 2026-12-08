use ::bytes::Bytes;
use std::borrow::Cow;

use crate::impls::{impl_as_bytes, impl_sealed_for_sized};

impl_as_bytes!(
    /// Borrows the bytes visible through this buffer.
    ///
    /// [`into_bytes`](crate::AsBytes::into_bytes) uses the buffer's conversion to
    /// [`Vec<u8>`]. A uniquely owned, transferable allocation is reused;
    /// static data, shared buffers, and [`Bytes::from_owner`] storage are copied.
    /// Converting a sliced buffer may move its bytes within the allocation.
    ///
    /// Checked and lossy string conversions validate UTF-8.
    Bytes {
        /// Borrows the bytes visible through this buffer.
        #[inline]
        fn as_bytes(&self) -> &[u8] {
            self.as_ref()
        }

        /// Converts the visible bytes using [`Vec::from`].
        ///
        /// Allocation reuse depends on the buffer's ownership and backing storage.
        #[inline]
        fn into_bytes(self) -> Vec<u8> {
            // Let bytes decide whether its backing storage can be reused.
            Vec::from(self)
        }
    }
);

impl_sealed_for_sized!(Bytes);

/// Converts to an owned byte buffer using [`AsBytes::into_bytes`](crate::AsBytes::into_bytes).
impl crate::IntoCow for Bytes {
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
impl crate::IntoCow for &Bytes {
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
impl crate::IntoCow for &mut Bytes {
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

    use ::bytes::{Bytes, BytesMut};

    use crate::{AsBytes, IntoCow};

    #[test]
    fn as_bytes_bytes_exposes_stable_contents() {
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
            let storage = Bytes::from(source);
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_bytes_stays_stable_when_cloned_and_dropped() {
        // Cloning box-backed Bytes promotes its ownership metadata to shared storage.
        let storage = Bytes::from(Box::<[u8]>::from(b"a\0\xffz".as_slice()));
        let bytes = AsBytes::as_bytes(&storage);
        assert_eq!(bytes, b"a\0\xffz");
        assert!(storage.is_unique());

        let shared = storage.clone();
        assert!(!storage.is_unique());
        assert_eq!(AsBytes::as_bytes(&storage), b"a\0\xffz");
        assert!(std::ptr::eq(bytes, AsBytes::as_bytes(&storage)));
        assert!(std::ptr::eq(bytes, AsBytes::as_bytes(&shared)));

        drop(shared);
        assert!(storage.is_unique());
        assert_eq!(AsBytes::as_bytes(&storage), b"a\0\xffz");
        assert!(std::ptr::eq(bytes, AsBytes::as_bytes(&storage)));
    }

    #[test]
    fn as_bytes_bytes_keeps_initial_view_when_owner_state_changes() {
        use std::sync::atomic::{AtomicBool, Ordering};

        struct SwitchingOwner(Arc<AtomicBool>);

        impl AsRef<[u8]> for SwitchingOwner {
            fn as_ref(&self) -> &[u8] {
                if self.0.load(Ordering::Relaxed) {
                    b"other"
                } else {
                    b"a\0\xffz"
                }
            }
        }

        // The owner must be Send; an atomic flag lets us update it after the move.
        let select_other = Arc::new(AtomicBool::new(false));
        let storage = Bytes::from_owner(SwitchingOwner(Arc::clone(&select_other)));
        let bytes = AsBytes::as_bytes(&storage);
        assert_eq!(bytes, b"a\0\xffz");

        select_other.store(true, Ordering::Relaxed);
        assert!(select_other.load(Ordering::Relaxed));
        assert_eq!(AsBytes::as_bytes(&storage), b"a\0\xffz");
        assert!(std::ptr::eq(bytes, AsBytes::as_bytes(&storage)));
    }

    #[test]
    fn as_bytes_bytes_matches_as_ref() {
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
            let storage = Bytes::from(source);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsRef::<[u8]>::as_ref(&storage);
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_bytes_matches_deref() {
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
            let storage = Bytes::from(source);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn to_bytes_bytes_returns_an_independent_copy() {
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
            let storage = Bytes::from(source);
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
    fn into_bytes_bytes_reuses_buffer() {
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
            let storage = Bytes::from(source);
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
    fn into_bytes_empty_bytes_from_box() {
        let storage = Bytes::from(Box::<[u8]>::from([]));
        let capacity = 0;
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"");
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn into_bytes_bytes_from_box_reuses_allocation() {
        let storage = Bytes::from(Box::<[u8]>::from(b"text".as_slice()));
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = b"text".len();
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn into_bytes_bytes_from_frozen_bytes_mut_reuses_allocation() {
        let mut source = BytesMut::with_capacity(32);
        source.extend_from_slice(b"text");
        let source_capacity = source.capacity();
        let storage = source.freeze();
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
    fn into_bytes_static_bytes_copies() {
        let storage = Bytes::from_static(b"text");
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn into_bytes_owner_backed_bytes_copies() {
        let storage = Bytes::from_owner(Vec::from(b"text".as_slice()));
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn into_bytes_shared_bytes_copies() {
        let owner = Bytes::from(Vec::from(b"text".as_slice()));
        let storage = owner.clone();
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        assert_ne!(value.as_ptr(), address);
        assert_eq!(&owner[..], b"text");
    }

    #[test]
    fn into_bytes_bytes_compacts_unique_slice_into_original_allocation() {
        let mut original = Vec::with_capacity(64);
        original.extend_from_slice(b"prefix");
        original.extend_from_slice(b"text");
        let address = original.as_ptr();
        let capacity = original.capacity();
        let original = Bytes::from(original);
        let storage = original.slice(6..);
        assert_ne!(storage.as_ptr(), address);
        drop(original);
        let value = AsBytes::into_bytes(storage);
        assert_eq!(value, b"text");
        assert_eq!(value.as_ptr(), address);
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn into_cow_shared_reference_borrows_contents() {
        let source = Bytes::from_static(b"a\xff");
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, [u8]> = IntoCow::into_cow(&source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_mutable_reference_borrows_contents() {
        let mut source = Bytes::from_static(b"a\xff");
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, [u8]> = IntoCow::into_cow(&mut source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_unique_buffer_reuses_allocation() {
        let source = b"a\xff".to_vec();
        let storage = Bytes::from(source);
        let address = storage.as_ptr();
        let value: Cow<'_, [u8]> = IntoCow::into_cow(storage);
        assert!(matches!(value, Cow::Owned(_)));
        assert_eq!(value.as_ref(), b"a\xff");
        assert_eq!(value.as_ptr(), address);
    }

    #[test]
    fn into_cow_shared_bytes_copies_visible_range() {
        let source = Bytes::from(b"xa\xffz".to_vec());
        let storage = source.slice(1..3);
        let address = storage.as_ptr();
        let value: Cow<'_, [u8]> = IntoCow::into_cow(storage);
        assert!(matches!(value, Cow::Owned(_)));
        assert_eq!(value.as_ref(), b"a\xff");
        assert_ne!(value.as_ptr(), address);
        assert_eq!(source.as_ref(), b"xa\xffz");
    }

    #[test]
    fn try_borrow_str_bytes_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Bytes::from(source);
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_borrow_str_bytes_reports_invalid_utf8() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Bytes::from(source);
            let error = AsBytes::try_borrow_str(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_to_string_bytes_copies_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Bytes::from(source);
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
    fn try_to_string_bytes_reports_invalid_utf8_without_changing_storage() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Bytes::from(source);
            let error = AsBytes::try_to_string(&storage).unwrap_err();
            assert_eq!(error.valid_up_to(), valid_up_to);
            assert_eq!(error.error_len(), error_len);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn to_string_lossy_bytes_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Bytes::from(source);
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
    fn to_string_lossy_bytes_owns_replacement_text() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Bytes::from(source);
            let value = AsBytes::to_string_lossy(&storage);
            assert!(matches!(value, Cow::Owned(_)));
            assert_eq!(value, expected);
            assert_eq!(AsBytes::as_bytes(&storage), input);
        }
    }

    #[test]
    fn try_into_string_bytes_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let source_capacity = source.capacity();
            let storage = Bytes::from(source);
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
    fn try_into_string_bytes_error_keeps_buffer() {
        for (input, valid_up_to, error_len) in [
            (b"ok\xff".as_slice(), 2, Some(1)),
            (b"ok\xe2\x82", 2, None),
            (b"\xc0\x80", 0, Some(1)),
            (b"\xed\xa0\x80", 0, Some(1)),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);

            let storage = Bytes::from(source);
            let address = AsBytes::as_bytes(&storage).as_ptr();

            let error = AsBytes::try_into_string(storage).unwrap_err();
            assert_eq!(error.utf8_error().valid_up_to(), valid_up_to);
            assert_eq!(error.utf8_error().error_len(), error_len);
            let bytes = error.into_inner();
            assert_eq!(AsBytes::as_bytes(&bytes), input);

            assert_eq!(AsBytes::as_bytes(&bytes).as_ptr(), address);
        }
    }

    #[test]
    fn try_into_string_empty_bytes_from_box() {
        let storage = Bytes::from(Box::<[u8]>::from([]));
        let capacity = 0;
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "");
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn try_into_string_bytes_from_box_reuses_allocation() {
        let storage = Bytes::from(Box::<[u8]>::from(b"text".as_slice()));
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = b"text".len();
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn try_into_string_bytes_from_frozen_bytes_mut_reuses_allocation() {
        let mut source = BytesMut::with_capacity(32);
        source.extend_from_slice(b"text");
        let source_capacity = source.capacity();
        let storage = source.freeze();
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
    fn try_into_string_static_bytes_copies() {
        let storage = Bytes::from_static(b"text");
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn try_into_string_owner_backed_bytes_copies() {
        let storage = Bytes::from_owner(Vec::from(b"text".as_slice()));
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn try_into_string_shared_bytes_copies() {
        let owner = Bytes::from(Vec::from(b"text".as_slice()));
        let storage = owner.clone();
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
        assert_eq!(&owner[..], b"text");
    }

    #[test]
    fn try_into_string_bytes_compacts_unique_slice_into_original_allocation() {
        let mut original = Vec::with_capacity(64);
        original.extend_from_slice(b"prefix");
        original.extend_from_slice(b"text");
        let address = original.as_ptr();
        let capacity = original.capacity();
        let original = Bytes::from(original);
        let storage = original.slice(6..);
        assert_ne!(storage.as_ptr(), address);
        drop(original);
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "text");
        assert_eq!(value.as_ptr(), address);
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn try_into_string_bytes_from_box_error_keeps_allocation() {
        let storage = Bytes::from(Box::<[u8]>::from(b"ok\xff".as_slice()));
        let address = AsBytes::as_bytes(&storage).as_ptr();

        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn try_into_string_bytes_from_frozen_bytes_mut_error_keeps_allocation() {
        let mut source = BytesMut::with_capacity(32);
        source.extend_from_slice(b"ok\xff");

        let storage = source.freeze();
        let address = AsBytes::as_bytes(&storage).as_ptr();

        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn try_into_string_static_bytes_error_returns_original() {
        let storage = Bytes::from_static(b"ok\xff");
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn try_into_string_owner_backed_bytes_error_returns_original() {
        let storage = Bytes::from_owner(Vec::from(b"ok\xff".as_slice()));
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn try_into_string_shared_bytes_error_returns_original() {
        let owner = Bytes::from(Vec::from(b"ok\xff".as_slice()));
        let storage = owner.clone();
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
        assert_eq!(&owner[..], b"ok\xff");
    }

    #[test]
    fn try_into_string_bytes_error_preserves_slice_offset() {
        let mut original = Vec::with_capacity(64);
        original.extend_from_slice(b"prefix");
        original.extend_from_slice(b"ok\xff");
        let address = original.as_ptr();

        let original = Bytes::from(original);
        let storage = original.slice(6..);
        assert_ne!(storage.as_ptr(), address);
        drop(original);
        let address = storage.as_ptr();
        let error = AsBytes::try_into_string(storage).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(AsBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn into_string_lossy_bytes_valid_utf8_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let source_capacity = source.capacity();
            let storage = Bytes::from(source);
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
    fn into_string_lossy_bytes_replaces_invalid_utf8() {
        for (input, expected) in [
            (b"a\xffb".as_slice(), "a�b"),
            (b"ok\xe2\x82", "ok�"),
            (b"\xc0\x80", "��"),
            (b"\xed\xa0\x80", "���"),
        ] {
            let mut source = Vec::with_capacity(input.len() + 32);
            source.extend_from_slice(input);
            let storage = Bytes::from(source);
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
        }
    }

    #[test]
    fn into_string_lossy_empty_bytes_from_box() {
        let storage = Bytes::from(Box::<[u8]>::from([]));
        let capacity = 0;
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "");
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn into_string_lossy_bytes_from_box_reuses_allocation() {
        let storage = Bytes::from(Box::<[u8]>::from(b"text".as_slice()));
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = b"text".len();
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn into_string_lossy_bytes_from_frozen_bytes_mut_reuses_allocation() {
        let mut source = BytesMut::with_capacity(32);
        source.extend_from_slice(b"text");
        let source_capacity = source.capacity();
        let storage = source.freeze();
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let capacity = source_capacity;
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "text");
        if capacity != 0 {
            assert_eq!(value.as_ptr(), address);
        }
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn into_string_lossy_static_bytes_copies() {
        let storage = Bytes::from_static(b"text");
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn into_string_lossy_owner_backed_bytes_copies() {
        let storage = Bytes::from_owner(Vec::from(b"text".as_slice()));
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn into_string_lossy_shared_bytes_copies() {
        let owner = Bytes::from(Vec::from(b"text".as_slice()));
        let storage = owner.clone();
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
        assert_eq!(&owner[..], b"text");
    }

    #[test]
    fn into_string_lossy_bytes_compacts_unique_slice_into_original_allocation() {
        let mut original = Vec::with_capacity(64);
        original.extend_from_slice(b"prefix");
        original.extend_from_slice(b"text");
        let address = original.as_ptr();
        let capacity = original.capacity();
        let original = Bytes::from(original);
        let storage = original.slice(6..);
        assert_ne!(storage.as_ptr(), address);
        drop(original);
        let value = AsBytes::into_string_lossy(storage);
        assert_eq!(value, "text");
        assert_eq!(value.as_ptr(), address);
        assert_eq!(value.capacity(), capacity);
    }

    #[test]
    fn box_into_bytes_bytes_reuses_inner_buffer() {
        let storage: Box<Bytes> = Box::new(Bytes::from(Vec::from(b"text".as_slice())));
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
    fn rc_into_bytes_bytes_reuses_inner_buffer() {
        let storage: Rc<Bytes> = Rc::new(Bytes::from(Vec::from(b"text".as_slice())));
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
    fn arc_into_bytes_bytes_reuses_inner_buffer() {
        let storage: Arc<Bytes> = Arc::new(Bytes::from(Vec::from(b"text".as_slice())));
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
    fn box_into_string_bytes_reuses_inner_buffer() {
        let storage: Box<Bytes> = Box::new(Bytes::from(Vec::from(b"text".as_slice())));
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
    fn rc_into_string_bytes_reuses_inner_buffer() {
        let storage: Rc<Bytes> = Rc::new(Bytes::from(Vec::from(b"text".as_slice())));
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
    fn arc_into_string_bytes_reuses_inner_buffer() {
        let storage: Arc<Bytes> = Arc::new(Bytes::from(Vec::from(b"text".as_slice())));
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
    fn borrow_sliced_bytes_exposes_same_slice() {
        let source = ::bytes::Bytes::from_static(b"prefixa\xff").slice(6..);
        let borrowed: &[u8] = std::borrow::Borrow::borrow(&source);
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
        assert_eq!(AsBytes::as_bytes(borrowed), b"a\xff");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&source),
            AsBytes::as_bytes(borrowed)
        ));
    }

    #[test]
    fn to_owned_sliced_bytes_preserves_contents() {
        let source = ::bytes::Bytes::from_static(b"prefixa\xff").slice(6..);
        let owned: ::bytes::Bytes = ToOwned::to_owned(&source);
        assert_eq!(AsBytes::as_bytes(&owned), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }

    #[test]
    fn clone_into_sliced_bytes_replaces_contents() {
        let source = ::bytes::Bytes::from_static(b"prefixa\xff").slice(6..);
        let mut target: ::bytes::Bytes = ::bytes::Bytes::from_static(b"old");
        ToOwned::clone_into(&source, &mut target);
        assert_eq!(AsBytes::as_bytes(&target), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
    }
}
