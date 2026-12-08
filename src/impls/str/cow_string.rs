use std::borrow::Cow;

use crate::impls::{impl_as_bytes, impl_sealed_for_sized};
use crate::{AsStr, FromUtf8Error, Utf8Error};

impl_as_bytes!(
    /// Borrows UTF-8 text from the borrowed or owned string without revalidation.
    ///
    /// Consuming conversions reuse an owned string's buffer and capacity,
    /// or clone a borrowed string. Copying conversions copy either variant.
    /// Checked string conversions always succeed, and
    /// [`to_string_lossy`](crate::AsBytes::to_string_lossy) returns a borrowed string.
    Cow<'_, String> {
        /// Borrows the UTF-8 bytes of the borrowed or owned string.
        #[inline]
        fn as_bytes(&self) -> &[u8] {
            self.as_ref().as_bytes()
        }

        /// Reuses an owned string's buffer and capacity, or clones a borrowed string.
        #[inline]
        fn into_bytes(self) -> Vec<u8> {
            String::into_bytes(self.into_owned())
        }

        /// Borrows the string without checking UTF-8.
        #[inline]
        fn try_borrow_str(&self) -> Result<&str, Utf8Error> {
            Ok(AsStr::as_str(self))
        }

        /// Copies the string without checking UTF-8.
        #[inline]
        fn try_to_string(&self) -> Result<String, Utf8Error> {
            Ok(self.as_ref().clone())
        }

        /// Borrows the string without allocating or checking UTF-8.
        #[inline]
        fn to_string_lossy(&self) -> Cow<'_, str> {
            Cow::Borrowed(self.as_ref().as_str())
        }

        /// Reuses an owned string or copies a borrowed string, without checking UTF-8.
        #[inline]
        fn try_into_string(self) -> Result<String, FromUtf8Error<Self>> {
            Ok(AsStr::into_string(self))
        }
    }
);

impl_sealed_for_sized!(Cow<'_, String>);

/// Borrows either variant; consuming reuses an owned string or clones a borrowed string.
impl AsStr for Cow<'_, String> {
    #[inline]
    fn as_str(&self) -> &str {
        self.as_ref().as_str()
    }

    #[inline]
    fn into_string(self) -> String {
        self.into_owned()
    }
}

/// Borrows the referenced string as [`str`](prim@str) or transfers the owned string.
impl crate::IntoCow for Cow<'_, String> {
    type Borrowed = str;

    /// Keeps borrowed storage borrowed and transfers owned storage.
    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, str>
    where
        Self: 'a,
    {
        match self {
            Cow::Borrowed(value) => Cow::Borrowed(value.as_str()),
            Cow::Owned(value) => Cow::Owned(value),
        }
    }
}

/// Borrows the referenced contents without copying.
impl crate::IntoCow for &Cow<'_, String> {
    type Borrowed = str;

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(Cow::as_ref(self).as_str())
    }
}

/// Borrows the referenced contents without copying.
impl crate::IntoCow for &mut Cow<'_, String> {
    type Borrowed = str;

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(Cow::as_ref(self).as_str())
    }
}

#[cfg(test)]
// Cow<String> has its own implementation to exercise.
#[allow(clippy::owned_cow)]
mod tests {
    use std::borrow::Cow;
    use std::rc::Rc;
    use std::sync::Arc;

    use crate::{AsBytes, AsStr, IntoCow};

    #[test]
    fn as_str_cow_string_owned_matches_bytes_and_deref() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let storage: Cow<'_, String> = Cow::Owned(String::from(expected));
            let value = AsStr::as_str(&storage);
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
            let target = AsStr::as_str(std::ops::Deref::deref(&storage));
            assert_eq!(target, value);
            assert!(std::ptr::eq(value, target));
        }
    }

    #[test]
    fn as_str_cow_string_borrowed_matches_bytes_and_deref() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let source = String::from(expected);
            let storage: Cow<'_, String> = Cow::Borrowed(&source);
            let value = AsStr::as_str(&storage);
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
            let target = AsStr::as_str(std::ops::Deref::deref(&storage));
            assert_eq!(target, value);
            assert!(std::ptr::eq(value, target));
        }
    }

    #[test]
    fn as_bytes_cow_string_borrowed_exposes_stable_contents() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Borrowed(&source);
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_cow_string_borrowed_matches_deref() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Borrowed(&source);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn as_bytes_cow_string_owned_exposes_stable_contents() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Owned(source);
            assert_eq!(AsBytes::as_bytes(&storage), input);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(&storage), input);
            assert_eq!(AsBytes::as_bytes(&storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_cow_string_owned_matches_deref() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Owned(source);
            let bytes = AsBytes::as_bytes(&storage);
            let other = AsBytes::as_bytes(std::ops::Deref::deref(&storage));
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn to_bytes_cow_string_borrowed_returns_an_independent_copy() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Borrowed(&source);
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
    fn to_bytes_cow_string_owned_returns_an_independent_copy() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Owned(source);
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
    fn into_bytes_cow_string_borrowed_copies_storage() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Borrowed(&source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let bytes = AsBytes::into_bytes(storage);
            assert_eq!(bytes, input);
            if !input.is_empty() {
                assert_ne!(bytes.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_bytes_cow_string_owned_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Owned(source);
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
        let source: Cow<'_, String> = Cow::Owned(String::from("étext"));
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, str> = IntoCow::into_cow(&source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_mutable_reference_borrows_contents() {
        let mut source: Cow<'_, String> = Cow::Owned(String::from("étext"));
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, str> = IntoCow::into_cow(&mut source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_borrowed_keeps_original_slice() {
        let mut source = String::with_capacity(32);
        source.push_str("étext");
        let address = source.as_ptr();
        let storage: Cow<'_, String> = Cow::Borrowed(&source);
        let value: Cow<'_, str> = IntoCow::into_cow(storage);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(value.as_ref(), "étext");
        assert_eq!(value.as_ptr(), address);
    }

    #[test]
    fn into_cow_owned_transfers_buffer_and_capacity() {
        let mut source = String::with_capacity(32);
        source.push_str("étext");
        let address = source.as_ptr();
        let capacity = source.capacity();
        let storage: Cow<'_, String> = Cow::Owned(source);
        let value: Cow<'_, str> = IntoCow::into_cow(storage);
        let Cow::Owned(owned) = value else {
            panic!("expected owned storage")
        };
        assert_eq!(owned, "étext");
        assert_eq!(owned.as_ptr(), address);
        assert_eq!(owned.capacity(), capacity);
    }

    #[test]
    fn try_borrow_str_cow_string_borrowed_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Borrowed(&source);
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_borrow_str_cow_string_owned_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Owned(source);
            let value = AsBytes::try_borrow_str(&storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn try_to_string_cow_string_borrowed_copies_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Borrowed(&source);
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
    fn try_to_string_cow_string_owned_copies_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Owned(source);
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
    fn to_string_lossy_cow_string_borrowed_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Borrowed(&source);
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
    fn to_string_lossy_cow_string_owned_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Owned(source);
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
    fn try_into_string_cow_string_borrowed_copies_storage() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Borrowed(&source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::try_into_string(storage).unwrap();
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn try_into_string_cow_string_owned_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Owned(source);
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
    fn into_string_lossy_cow_string_borrowed_valid_utf8_copies_storage() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Borrowed(&source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsBytes::into_string_lossy(storage);
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_string_lossy_cow_string_owned_valid_utf8_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Owned(source);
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
    fn into_string_cow_string_borrowed_copies_storage() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Borrowed(&source);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let value = AsStr::into_string(storage);
            assert_eq!(value, expected);
            if !input.is_empty() {
                assert_ne!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn into_string_cow_string_owned_reuses_buffer() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let mut source = String::with_capacity(expected.len() + 32);
            source.push_str(expected);
            let storage: Cow<'_, String> = Cow::Owned(source);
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
    fn box_into_bytes_owned_cow_string_reuses_inner_buffer() {
        let storage: Box<Cow<'static, String>> = Box::new(Cow::Owned(String::from("text")));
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
    fn rc_into_bytes_owned_cow_string_reuses_inner_buffer() {
        let storage: Rc<Cow<'static, String>> = Rc::new(Cow::Owned(String::from("text")));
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
    fn arc_into_bytes_owned_cow_string_reuses_inner_buffer() {
        let storage: Arc<Cow<'static, String>> = Arc::new(Cow::Owned(String::from("text")));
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
    fn box_into_string_owned_cow_string_reuses_inner_buffer() {
        let storage: Box<Cow<'static, String>> = Box::new(Cow::Owned(String::from("text")));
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
    fn rc_into_string_owned_cow_string_reuses_inner_buffer() {
        let storage: Rc<Cow<'static, String>> = Rc::new(Cow::Owned(String::from("text")));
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
    fn arc_into_string_owned_cow_string_reuses_inner_buffer() {
        let storage: Arc<Cow<'static, String>> = Arc::new(Cow::Owned(String::from("text")));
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
    fn borrow_borrowed_preserves_trait_view() {
        let source = String::from("étext");
        let value: Cow<'_, String> = Cow::Borrowed(&source);
        let borrowed: &String = std::borrow::Borrow::borrow(&value);
        assert_eq!(AsBytes::as_bytes(&value), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(borrowed), "étext".as_bytes());
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&value),
            AsBytes::as_bytes(borrowed)
        ));
        assert_eq!(AsStr::as_str(&value), "étext");
        assert_eq!(AsStr::as_str(borrowed), "étext");
        assert!(std::ptr::eq(AsStr::as_str(&value), AsStr::as_str(borrowed)));
    }

    #[test]
    fn borrow_owned_preserves_trait_view() {
        let source = String::from("étext");
        let value: Cow<'_, String> = Cow::Owned(source);
        let borrowed: &String = std::borrow::Borrow::borrow(&value);
        assert_eq!(AsBytes::as_bytes(&value), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(borrowed), "étext".as_bytes());
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&value),
            AsBytes::as_bytes(borrowed)
        ));
        assert_eq!(AsStr::as_str(&value), "étext");
        assert_eq!(AsStr::as_str(borrowed), "étext");
        assert!(std::ptr::eq(AsStr::as_str(&value), AsStr::as_str(borrowed)));
    }

    #[test]
    fn to_owned_borrowed_cow_preserves_contents() {
        let buffer = String::from("étext");
        let source: Cow<'_, String> = Cow::Borrowed(&buffer);
        let value: Cow<'_, String> = ToOwned::to_owned(&source);
        assert_eq!(AsBytes::as_bytes(&value), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(&source), "étext".as_bytes());
        assert_eq!(crate::AsStr::as_str(&value), "étext");
    }

    #[test]
    fn to_owned_owned_cow_preserves_contents() {
        let buffer = String::from("étext");
        let source: Cow<'_, String> = Cow::Owned(buffer);
        let value: Cow<'_, String> = ToOwned::to_owned(&source);
        assert_eq!(AsBytes::as_bytes(&value), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(&source), "étext".as_bytes());
        assert_eq!(crate::AsStr::as_str(&value), "étext");
    }

    #[test]
    fn clone_into_borrowed_cow_preserves_contents() {
        let buffer = String::from("étext");
        let source: Cow<'_, String> = Cow::Borrowed(&buffer);
        let mut value: Cow<'_, String> = Cow::Owned(String::from("old"));
        ToOwned::clone_into(&source, &mut value);
        assert_eq!(AsBytes::as_bytes(&value), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(&source), "étext".as_bytes());
        assert_eq!(crate::AsStr::as_str(&value), "étext");
    }

    #[test]
    fn clone_into_owned_cow_preserves_contents() {
        let buffer = String::from("étext");
        let source: Cow<'_, String> = Cow::Owned(buffer);
        let mut value: Cow<'_, String> = Cow::Owned(String::from("old"));
        ToOwned::clone_into(&source, &mut value);
        assert_eq!(AsBytes::as_bytes(&value), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(&source), "étext".as_bytes());
        assert_eq!(crate::AsStr::as_str(&value), "étext");
    }
}
