use std::borrow::Cow;

use crate::impls::{impl_as_bytes, impl_sealed_for_sized};
use crate::{AsStr, FromUtf8Error, Utf8Error};

impl_as_bytes!(
    /// Uses the string's UTF-8 bytes without validating them again.
    ///
    /// Consuming conversions retain the buffer and capacity.
    /// Borrowing conversions return a view of the string; copying conversions
    /// leave the original unchanged. Checked string conversions always succeed,
    /// and [`to_string_lossy`](crate::AsBytes::to_string_lossy) returns a borrowed string.
    String {
        /// Borrows the UTF-8 bytes of the string.
        #[inline]
        fn as_bytes(&self) -> &[u8] {
            String::as_bytes(self)
        }

        /// Converts the string into bytes, preserving its buffer and capacity.
        #[inline]
        fn into_bytes(self) -> Vec<u8> {
            String::into_bytes(self)
        }

        /// Borrows the string without checking UTF-8.
        #[inline]
        fn try_borrow_str(&self) -> Result<&str, Utf8Error> {
            Ok(AsStr::as_str(self))
        }

        /// Clones the string without checking UTF-8.
        #[inline]
        fn try_to_string(&self) -> Result<String, Utf8Error> {
            Ok(self.clone())
        }

        /// Borrows the string without allocating or checking UTF-8.
        #[inline]
        fn to_string_lossy(&self) -> Cow<'_, str> {
            Cow::Borrowed(self.as_str())
        }

        /// Returns this string unchanged, preserving its buffer and capacity.
        #[inline]
        fn try_into_string(self) -> Result<String, FromUtf8Error<Self>> {
            Ok(AsStr::into_string(self))
        }
    }
);

impl_sealed_for_sized!(String);

/// Borrows the string or moves it unchanged, preserving its buffer and capacity.
impl AsStr for String {
    #[inline]
    fn as_str(&self) -> &str {
        String::as_str(self)
    }

    #[inline]
    fn into_string(self) -> String {
        self
    }
}

/// Transfers the string's buffer and capacity into an owned [`Cow`](std::borrow::Cow).
impl crate::IntoCow for String {
    type Borrowed = str;

    /// Transfers the owned value without copying its contents.
    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, str>
    where
        Self: 'a,
    {
        Cow::Owned(self)
    }
}

/// Borrows the referenced contents without copying.
impl crate::IntoCow for &String {
    type Borrowed = str;

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(String::as_str(self))
    }
}

/// Borrows the referenced contents without copying.
impl crate::IntoCow for &mut String {
    type Borrowed = str;

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(String::as_str(self))
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::rc::Rc;
    use std::sync::Arc;

    use crate::{AsBytes, AsStr, IntoCow};

    #[test]
    fn as_str_string_matches_bytes_and_deref() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let storage = String::from(expected);
            let value = AsStr::as_str(&storage);
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
            let target = AsStr::as_str(std::ops::Deref::deref(&storage));
            assert_eq!(target, value);
            assert!(std::ptr::eq(value, target));
        }
    }

    #[test]
    fn as_bytes_string_exposes_stable_contents() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut storage = String::with_capacity(expected.len() + 32);
            storage.push_str(expected);
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_string_matches_as_ref() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut storage = String::with_capacity(expected.len() + 32);
            storage.push_str(expected);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsRef::<[u8]>::as_ref(&storage);
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_string_matches_deref() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut storage = String::with_capacity(expected.len() + 32);
            storage.push_str(expected);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn to_bytes_string_returns_an_independent_copy() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut storage = String::with_capacity(expected.len() + 32);
            storage.push_str(expected);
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
    fn into_bytes_string_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut storage = String::with_capacity(expected.len() + 32);
            storage.push_str(expected);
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
    fn into_cow_shared_reference_borrows_contents() {
        let source = String::from("étext");
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, str> = IntoCow::into_cow(&source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_mutable_reference_borrows_contents() {
        let mut source = String::from("étext");
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, str> = IntoCow::into_cow(&mut source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_transfers_buffer_and_capacity() {
        let mut source = String::with_capacity(32);
        source.push_str("étext");
        let address = source.as_ptr();
        let capacity = source.capacity();
        let value: Cow<'_, str> = IntoCow::into_cow(source);
        let Cow::Owned(owned) = value else {
            panic!("expected owned storage")
        };
        assert_eq!(owned, "étext");
        assert_eq!(owned.as_ptr(), address);
        assert_eq!(owned.capacity(), capacity);
    }

    #[test]
    fn try_borrow_str_string_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut storage = String::with_capacity(expected.len() + 32);
            storage.push_str(expected);
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_to_string_string_copies_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut storage = String::with_capacity(expected.len() + 32);
            storage.push_str(expected);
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
    fn to_string_lossy_string_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut storage = String::with_capacity(expected.len() + 32);
            storage.push_str(expected);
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
    fn try_into_string_string_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut storage = String::with_capacity(expected.len() + 32);
            storage.push_str(expected);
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
    fn into_string_lossy_string_valid_utf8_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut storage = String::with_capacity(expected.len() + 32);
            storage.push_str(expected);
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
    fn into_string_string_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut storage = String::with_capacity(expected.len() + 32);
            storage.push_str(expected);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = storage.capacity();
            let value = AsStr::into_string(storage);
            assert_eq!(value, expected);
            assert_eq!(value.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn box_into_bytes_string_reuses_inner_buffer() {
        let storage: Box<String> = Box::new(String::from("text"));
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
    fn rc_into_bytes_string_reuses_inner_buffer() {
        let storage: Rc<String> = Rc::new(String::from("text"));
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
    fn arc_into_bytes_string_reuses_inner_buffer() {
        let storage: Arc<String> = Arc::new(String::from("text"));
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
    fn box_into_string_string_reuses_inner_buffer() {
        let storage: Box<String> = Box::new(String::from("text"));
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
    fn rc_into_string_string_reuses_inner_buffer() {
        let storage: Rc<String> = Rc::new(String::from("text"));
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
    fn arc_into_string_string_reuses_inner_buffer() {
        let storage: Arc<String> = Arc::new(String::from("text"));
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
    fn borrow_string_exposes_same_slice() {
        let source = String::from("étext");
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
    fn to_owned_string_preserves_contents() {
        let source = String::from("étext");
        let owned: String = ToOwned::to_owned(&source);
        assert_eq!(AsBytes::as_bytes(&owned), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(&source), "étext".as_bytes());
        assert_eq!(crate::AsStr::as_str(&owned), "étext");
    }

    #[test]
    fn clone_into_string_replaces_contents() {
        let source = String::from("étext");
        let mut target: String = String::from("old");
        ToOwned::clone_into(&source, &mut target);
        assert_eq!(AsBytes::as_bytes(&target), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(&source), "étext".as_bytes());
        assert_eq!(crate::AsStr::as_str(&target), "étext");
    }

    #[test]
    fn into_std_cow_string_preserves_owned_buffer() {
        let mut source = String::with_capacity(32);
        source.push_str("étext");
        let address = AsBytes::as_bytes(&source).as_ptr();
        assert_eq!(AsBytes::as_bytes(&source), "étext".as_bytes());
        let capacity = source.capacity();
        let value: std::borrow::Cow<'_, str> = source.into();
        assert!(matches!(value, Cow::Owned(_)));
        assert_eq!(AsBytes::as_bytes(&value), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
        assert_eq!(crate::AsStr::as_str(&value), "étext");
        let owned = value.into_owned();
        assert_eq!(AsBytes::as_bytes(&owned), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(&owned).as_ptr(), address);
        assert_eq!(owned.capacity(), capacity);
    }
}
