use std::borrow::Cow;

use crate::AsBytes;

/// Converts string and byte storage into a borrowed or owned [`Cow`].
///
/// [`Borrowed`](Self::Borrowed) determines the result's borrowed type. This
/// trait is sealed and cannot be implemented outside this crate.
///
/// # Guarantees
///
/// - [`Borrowed`](Self::Borrowed), its [`Owned`](ToOwned::Owned) type, and the
///   resulting [`Cow`] all implement [`AsBytes`]. The conversion preserves the
///   bytes returned by [`AsBytes::as_bytes`] without validating UTF-8.
/// - If `Self` implements [`AsStr`](crate::AsStr), these types also implement
///   [`AsStr`](crate::AsStr), and the conversion preserves the string contents
///   returned by [`as_str`](crate::AsStr::as_str).
/// - References and borrowed [`Cow`] values produce [`Cow::Borrowed`] over the
///   same byte slice exposed by [`AsBytes::as_bytes`], without allocating or
///   copying.
/// - Owned [`Cow`] values produce [`Cow::Owned`].
/// - Owned values of type [`Borrowed::Owned`](ToOwned::Owned) are moved into
///   [`Cow::Owned`] without allocating or copying. This also applies to the
///   owned contents of a [`Cow`] when they have that type.
///
/// When [`Borrowed`](Self::Borrowed) is generic, using the resulting [`Cow`]
/// through an [`AsBytes`] bound requires an explicit bound on that [`Cow`]:
///
/// ```
/// use std::borrow::Cow;
/// use stringbytes::{AsBytes, IntoCow};
///
/// fn into_bytes<'a, T>(value: T) -> Vec<u8>
/// where
///     T: IntoCow + 'a,
///     Cow<'a, T::Borrowed>: AsBytes,
/// {
///     let cow: Cow<'a, T::Borrowed> = value.into_cow();
///     AsBytes::into_bytes(cow)
/// }
///
/// assert_eq!(into_bytes(b"a\xff".as_slice()), b"a\xff");
/// ```
///
/// Similarly, `T: AsStr + IntoCow` does not imply `T::Borrowed: AsStr` to the
/// compiler. Use `T: AsStr + IntoCow<Borrowed = str>` when the result needs to
/// be a [`Cow<str>`](Cow).
pub trait IntoCow: AsBytes {
    /// The borrowed type used by [`into_cow`](Self::into_cow).
    ///
    /// This is [`str`](prim@str) for strings, [`[u8]`](prim@slice) for byte
    /// buffers, and [`CStr`](std::ffi::CStr) for C strings.
    /// Both this type and its [`ToOwned::Owned`] type implement [`AsBytes`].
    type Borrowed: AsBytes + ToOwned<Owned: AsBytes> + ?Sized;

    /// Converts `self` into a [`Cow`], preserving its contents.
    ///
    /// Uses [`Self::Borrowed`] as the borrowed type. References and borrowed
    /// [`Cow`] values remain borrowed. Owned buffers are transferred where
    /// possible; shared byte buffers and inline storage are copied. This method
    /// does not validate UTF-8.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::borrow::Cow;
    /// use stringbytes::{AsBytes, IntoCow};
    ///
    /// let source: &[u8] = b"a\xff";
    /// let borrowed: Cow<'_, [u8]> = source.into_cow();
    /// assert!(matches!(borrowed, Cow::Borrowed(_)));
    /// assert!(std::ptr::eq(borrowed.as_ref(), source));
    ///
    /// let borrowed: Cow<'_, str> = "hello".into_cow();
    /// assert!(matches!(borrowed, Cow::Borrowed("hello")));
    ///
    /// let source = String::from("hello");
    /// let address = source.as_ptr();
    /// let owned: Cow<'_, str> = source.into_cow();
    /// assert!(matches!(owned, Cow::Owned(_)));
    /// assert_eq!(owned.as_ptr(), address);
    ///
    /// let bytes: Cow<'_, [u8]> = vec![0xff].into_cow();
    /// assert_eq!(bytes.as_bytes(), &[0xff]);
    /// ```
    ///
    /// A borrowed result cannot outlive its source:
    ///
    /// ```compile_fail,E0597
    /// use std::borrow::Cow;
    /// use stringbytes::{AsBytes, IntoCow};
    ///
    /// let borrowed: Cow<'static, [u8]>;
    /// {
    ///     let bytes = vec![0xff];
    ///     borrowed = bytes.as_slice().into_cow();
    /// }
    /// ```
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: Sized + 'a;
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use crate::{AsBytes, AsStr, IntoCow};

    #[test]
    fn into_cow_generic_result_borrowed_and_owned_types_implement_as_bytes() {
        fn convert<'a, T>(value: T) -> Vec<u8>
        where
            T: IntoCow + 'a,
            Cow<'a, T::Borrowed>: AsBytes,
        {
            let cow: Cow<'a, T::Borrowed> = value.into_cow();
            // UFCS checks Cow itself rather than autodereferencing to Borrowed.
            assert_eq!(AsBytes::as_bytes(&cow), b"a\xff");
            assert_eq!(AsBytes::as_bytes(cow.as_ref()), b"a\xff");
            let owned = cow.into_owned();
            assert_eq!(owned.as_bytes(), b"a\xff");
            owned.into_bytes()
        }
        assert_eq!(convert(b"a\xff".to_vec()), b"a\xff");
    }

    #[test]
    fn into_cow_generic_as_str_returns_cow_str() {
        fn convert<T: AsStr + IntoCow<Borrowed = str>>(value: T) -> String {
            let cow = value.into_cow();
            assert_eq!(AsStr::as_str(&cow), "étext");
            assert_eq!(AsStr::as_str(cow.as_ref()), "étext");
            cow.into_string()
        }
        assert_eq!(convert(String::from("étext")), "étext");
    }
}
