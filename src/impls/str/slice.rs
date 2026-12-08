use std::borrow::Cow;
use std::rc::Rc;
use std::sync::Arc;

use crate::impls::impl_as_bytes;
use crate::{AsStr, FromUtf8Error, Sealed, Token, Utf8Error};

// str is unsized, so consuming conversions use owning pointer receivers.
impl_as_bytes!(
    /// Borrows UTF-8 text without validating it again.
    ///
    /// Checked string conversions always succeed, and
    /// [`to_string_lossy`](crate::AsBytes::to_string_lossy) returns a borrowed string.
    /// Owned results copy the text when using a reference,
    /// [`Rc<str>`](std::rc::Rc), or [`Arc<str>`](std::sync::Arc).
    /// [`Box<str>`] transfers its allocation when consumed into bytes or a string.
    str {
        /// Borrows the UTF-8 bytes of this string slice.
        #[inline]
        fn as_bytes(&self) -> &[u8] {
            str::as_bytes(self)
        }

        /// Returns this string slice without checking UTF-8.
        #[inline]
        fn try_borrow_str(&self) -> Result<&str, Utf8Error> {
            Ok(AsStr::as_str(self))
        }

        /// Copies this string without checking UTF-8.
        #[inline]
        fn try_to_string(&self) -> Result<String, Utf8Error> {
            Ok(self.to_owned())
        }

        /// Borrows this string without allocating or checking UTF-8.
        #[inline]
        fn to_string_lossy(&self) -> Cow<'_, str> {
            Cow::Borrowed(self)
        }
    }
);

impl Sealed for str {
    /// Converts the boxed string into bytes, reusing its allocation.
    #[inline]
    fn box_into_bytes(self: Box<Self>, _: Token) -> Vec<u8> {
        <[u8]>::into_vec(self.into_boxed_bytes())
    }

    /// Converts the boxed string into a [`String`] without reallocating or
    /// checking UTF-8 again.
    #[inline]
    fn box_into_string(self: Box<Self>, _: Token) -> Result<String, FromUtf8Error<Box<Self>>> {
        // String::from takes over the Box's allocation.
        Ok(String::from(self))
    }

    // Rc<str> and Arc<str> store reference counts alongside the bytes.
    // Their allocations cannot be transferred to String, so these
    // conversions copy even when only one strong reference remains.
    /// Copies the shared string without checking UTF-8.
    ///
    /// The allocation is not reused, even with only one strong owner.
    #[inline]
    fn rc_into_string(self: Rc<Self>, _: Token) -> Result<String, FromUtf8Error<Rc<Self>>> {
        Ok(String::from(&*self))
    }

    /// Copies the shared string without checking UTF-8.
    ///
    /// The allocation is not reused, even with only one strong owner.
    #[inline]
    fn arc_into_string(self: Arc<Self>, _: Token) -> Result<String, FromUtf8Error<Arc<Self>>> {
        Ok(String::from(&*self))
    }
}

/// Borrows this string slice without checking UTF-8.
impl AsStr for str {
    #[inline]
    fn as_str(&self) -> &str {
        self
    }
}

/// Borrows the referenced contents without copying.
impl crate::IntoCow for &str {
    type Borrowed = str;

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(self)
    }
}

/// Borrows the referenced contents without copying.
impl crate::IntoCow for &mut str {
    type Borrowed = str;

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
    use std::rc::Rc;
    use std::sync::Arc;

    use crate::{AsBytes, AsStr, IntoCow};

    #[test]
    fn as_str_slice_borrows_the_same_bytes() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let storage: &str = expected;
            let value = <str as AsStr>::as_str(storage);
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(&storage)));
        }
    }

    #[test]
    fn as_bytes_str_exposes_stable_contents() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let storage = expected;
            assert_eq!(AsBytes::as_bytes(storage), input);
            let address = AsBytes::as_bytes(storage).as_ptr();
            assert_eq!(AsBytes::as_bytes(storage), input);
            assert_eq!(AsBytes::as_bytes(storage).as_ptr(), address);
        }
    }

    #[test]
    fn as_bytes_str_matches_as_ref() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let storage = expected;
            let bytes = AsBytes::as_bytes(storage);
            let other = AsRef::<[u8]>::as_ref(storage);
            assert_eq!(bytes, input);
            assert_eq!(other, input);
            assert!(std::ptr::eq(bytes, other));
        }
    }

    #[test]
    fn to_bytes_str_returns_an_independent_copy() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let storage = expected;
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
        let source = String::from("étext");
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, str> = IntoCow::into_cow(source.as_str());
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_mutable_reference_borrows_contents() {
        let mut source = String::from("étext");
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, str> = IntoCow::into_cow(source.as_mut_str());
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn try_borrow_str_str_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let storage = expected;
            let value = AsBytes::try_borrow_str(storage).unwrap();
            assert_eq!(value, expected);
            assert!(std::ptr::eq(value.as_bytes(), AsBytes::as_bytes(storage)));
        }
    }

    #[test]
    fn try_to_string_str_copies_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let input = expected.as_bytes();
            let storage = expected;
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
    fn to_string_lossy_str_borrows_valid_utf8() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let storage = expected;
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
    fn box_into_bytes_str_reuses_allocation() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let storage: Box<str> = Box::<str>::from(expected);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = expected.len();
            let value = AsBytes::into_bytes(storage);
            assert_eq!(value, expected.as_bytes());
            assert_eq!(value.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn box_into_string_str_reuses_allocation() {
        for expected in ["", "text", "é说明", "\0e\u{301}"] {
            let storage: Box<str> = Box::<str>::from(expected);
            let address = AsBytes::as_bytes(&storage).as_ptr();
            let capacity = expected.len();
            let value = AsBytes::try_into_string(storage).unwrap();
            assert_eq!(value, expected);
            assert_eq!(value.capacity(), capacity);
            if capacity != 0 {
                assert_eq!(value.as_ptr(), address);
            }
        }
    }

    #[test]
    fn rc_into_string_unique_str_copies() {
        let storage = Rc::<str>::from("étext");
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "étext");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn rc_into_string_shared_str_copies() {
        let storage = Rc::<str>::from("étext");
        let other = Rc::clone(&storage);
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "étext");
        assert_ne!(value.as_ptr(), address);
        assert_eq!(&*other, "étext");
    }

    #[test]
    fn arc_into_string_unique_str_copies() {
        let storage = Arc::<str>::from("étext");
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "étext");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn arc_into_string_shared_str_copies() {
        let storage = Arc::<str>::from("étext");
        let other = Arc::clone(&storage);
        let address = AsBytes::as_bytes(&storage).as_ptr();
        let value = AsBytes::try_into_string(storage).unwrap();
        assert_eq!(value, "étext");
        assert_ne!(value.as_ptr(), address);
        assert_eq!(&*other, "étext");
    }

    #[test]
    fn borrow_str_exposes_same_slice() {
        let source: &str = "étext";
        let borrowed: &str = std::borrow::Borrow::borrow(source);
        assert_eq!(AsBytes::as_bytes(source), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(borrowed), "étext".as_bytes());
        assert!(std::ptr::eq(
            AsBytes::as_bytes(source),
            AsBytes::as_bytes(borrowed)
        ));
        assert_eq!(crate::AsStr::as_str(borrowed), "étext");
        assert!(std::ptr::eq(
            crate::AsStr::as_str(source),
            crate::AsStr::as_str(borrowed)
        ));
    }

    #[test]
    fn to_owned_str_preserves_contents() {
        let source: &str = "étext";
        let owned: String = ToOwned::to_owned(source);
        assert_eq!(AsBytes::as_bytes(&owned), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(source), "étext".as_bytes());
        assert_eq!(crate::AsStr::as_str(&owned), "étext");
    }

    #[test]
    fn clone_into_str_replaces_contents() {
        let source: &str = "étext";
        let mut target: String = String::from("old");
        ToOwned::clone_into(source, &mut target);
        assert_eq!(AsBytes::as_bytes(&target), "étext".as_bytes());
        assert_eq!(AsBytes::as_bytes(source), "étext".as_bytes());
        assert_eq!(crate::AsStr::as_str(&target), "étext");
    }

    #[test]
    fn into_std_cow_str_preserves_borrowed_bytes() {
        let source: &str = "étext";
        let bytes = AsBytes::as_bytes(&source);
        assert_eq!(bytes, "étext".as_bytes());
        let value: std::borrow::Cow<'_, str> = source.into();
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(&value), "étext".as_bytes());
        assert!(std::ptr::eq(AsBytes::as_bytes(&value), bytes));
        assert_eq!(crate::AsStr::as_str(&value), "étext");
    }
}
