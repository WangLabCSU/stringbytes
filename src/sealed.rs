use std::rc::Rc;
use std::sync::Arc;

use crate::{FromUtf8Error, StringBytes};

/// Seals StringBytes and supplies its internal pointer conversions.
///
/// StringBytes cannot be used as a trait object:
///
/// ```compile_fail,E0038
/// use stringbytes::StringBytes;
///
/// let bytes = Vec::<u8>::new();
/// let _: &dyn StringBytes = &bytes;
/// ```
///
/// A downstream subtrait cannot introduce a trait-object implementation either:
///
/// ```compile_fail,E0038
/// use stringbytes::StringBytes;
///
/// trait LocalStorage: StringBytes {}
/// impl LocalStorage for Vec<u8> {}
///
/// let bytes = Vec::<u8>::new();
/// let _: &dyn LocalStorage = &bytes;
/// ```
///
/// The crate-root import remains private:
///
/// ```compile_fail,E0603
/// use stringbytes::Sealed;
/// ```
///
/// Pointer conversion helpers are not part of the public trait:
///
/// ```compile_fail,E0576
/// use stringbytes::StringBytes;
///
/// let bytes = Box::<[u8]>::from(b"text".as_slice());
/// let _ = <[u8] as StringBytes>::box_into_bytes(bytes);
/// ```
#[doc(hidden)]
pub trait Sealed {
    // An associated constant prevents dyn compatibility without requiring Sized.
    // This keeps str, [u8], and CStr supported while excluding downstream trait
    // objects whose AsRef, AsMut, or Deref implementations we cannot control.
    const NON_DYN: () = ();

    /// Converts the contents of a [`Box`] into a [`Vec<u8>`].
    ///
    /// Reuses the allocation where possible and copies the bytes otherwise.
    ///
    /// Downstream code cannot call this helper, even through a generic bound:
    ///
    /// ```compile_fail,E0061
    /// use stringbytes::StringBytes;
    ///
    /// fn convert<T: StringBytes + ?Sized>(value: Box<T>) {
    ///     let _ = value.box_into_bytes();
    /// }
    /// ```
    #[inline]
    fn box_into_bytes(self: Box<Self>, _: Token) -> Vec<u8>
    where
        Self: StringBytes,
    {
        // Copy in place unless the contents can transfer an allocation.
        (*self).to_bytes()
    }

    /// Converts the contents of an [`Rc`] into a [`Vec<u8>`].
    ///
    /// Reuses the allocation where possible and copies the bytes otherwise.
    ///
    /// Downstream code cannot call this helper, even through a generic bound:
    ///
    /// ```compile_fail,E0061
    /// use stringbytes::StringBytes;
    /// use std::rc::Rc;
    ///
    /// fn convert<T: StringBytes + ?Sized>(value: Rc<T>) {
    ///     let _ = value.rc_into_bytes();
    /// }
    /// ```
    #[inline]
    fn rc_into_bytes(self: Rc<Self>, _: Token) -> Vec<u8>
    where
        Self: StringBytes,
    {
        (*self).to_bytes()
    }

    /// Converts the contents of an [`Arc`] into a [`Vec<u8>`].
    ///
    /// Reuses the allocation where possible and copies the bytes otherwise.
    ///
    /// Downstream code cannot call this helper, even through a generic bound:
    ///
    /// ```compile_fail,E0061
    /// use stringbytes::StringBytes;
    /// use std::sync::Arc;
    ///
    /// fn convert<T: StringBytes + ?Sized>(value: Arc<T>) {
    ///     let _ = value.arc_into_bytes();
    /// }
    /// ```
    #[inline]
    fn arc_into_bytes(self: Arc<Self>, _: Token) -> Vec<u8>
    where
        Self: StringBytes,
    {
        (*self).to_bytes()
    }

    /// Converts the contents of a [`Box`] into a [`String`].
    ///
    /// Allocation reuse follows [`Self::box_into_bytes`].
    ///
    /// # Errors
    ///
    /// Returns [`FromUtf8Error`] containing the original pointer if the bytes
    /// are not valid UTF-8. The pointer is returned unchanged.
    ///
    /// Downstream code cannot call this helper, even through a generic bound:
    ///
    /// ```compile_fail,E0061
    /// use stringbytes::StringBytes;
    ///
    /// fn convert<T: StringBytes + ?Sized>(value: Box<T>) {
    ///     let _ = value.box_into_string();
    /// }
    /// ```
    #[inline]
    fn box_into_string(self: Box<Self>, _: Token) -> Result<String, FromUtf8Error<Box<Self>>>
    where
        Self: StringBytes,
    {
        // Keep the pointer intact until validation succeeds; unwrapping first
        // would prevent returning the original allocation and ownership on error.
        match self.try_borrow_str() {
            Ok(_) => {
                // SAFETY: validation succeeded and box_into_bytes preserves the bytes.
                Ok(unsafe { String::from_utf8_unchecked(self.box_into_bytes(Token)) })
            }
            Err(error) => Err(FromUtf8Error::from_parts(self, error)),
        }
    }

    /// Converts the contents of an [`Rc`] into a [`String`].
    ///
    /// Allocation reuse follows [`Self::rc_into_bytes`].
    ///
    /// # Errors
    ///
    /// Returns [`FromUtf8Error`] containing the original pointer if the bytes
    /// are not valid UTF-8. The pointer is returned unchanged.
    ///
    /// Downstream code cannot call this helper, even through a generic bound:
    ///
    /// ```compile_fail,E0061
    /// use stringbytes::StringBytes;
    /// use std::rc::Rc;
    ///
    /// fn convert<T: StringBytes + ?Sized>(value: Rc<T>) {
    ///     let _ = value.rc_into_string();
    /// }
    /// ```
    #[inline]
    fn rc_into_string(self: Rc<Self>, _: Token) -> Result<String, FromUtf8Error<Rc<Self>>>
    where
        Self: StringBytes,
    {
        // Keep the pointer intact until validation succeeds; unwrapping first
        // would prevent returning the original allocation and ownership on error.
        match self.try_borrow_str() {
            Ok(_) => {
                // SAFETY: validation succeeded and rc_into_bytes preserves the bytes.
                Ok(unsafe { String::from_utf8_unchecked(self.rc_into_bytes(Token)) })
            }
            Err(error) => Err(FromUtf8Error::from_parts(self, error)),
        }
    }

    /// Converts the contents of an [`Arc`] into a [`String`].
    ///
    /// Allocation reuse follows [`Self::arc_into_bytes`].
    ///
    /// # Errors
    ///
    /// Returns [`FromUtf8Error`] containing the original pointer if the bytes
    /// are not valid UTF-8. The pointer is returned unchanged.
    ///
    /// Downstream code cannot call this helper, even through a generic bound:
    ///
    /// ```compile_fail,E0061
    /// use stringbytes::StringBytes;
    /// use std::sync::Arc;
    ///
    /// fn convert<T: StringBytes + ?Sized>(value: Arc<T>) {
    ///     let _ = value.arc_into_string();
    /// }
    /// ```
    #[inline]
    fn arc_into_string(self: Arc<Self>, _: Token) -> Result<String, FromUtf8Error<Arc<Self>>>
    where
        Self: StringBytes,
    {
        // Keep the pointer intact until validation succeeds; unwrapping first
        // would prevent returning the original allocation and ownership on error.
        match self.try_borrow_str() {
            Ok(_) => {
                // SAFETY: validation succeeded and arc_into_bytes preserves the bytes.
                Ok(unsafe { String::from_utf8_unchecked(self.arc_into_bytes(Token)) })
            }
            Err(error) => Err(FromUtf8Error::from_parts(self, error)),
        }
    }
}

/// Allows this crate to call the hidden pointer conversion methods.
///
/// A private module alone does not prevent calls to a supertrait's methods
/// through a generic bound. Requiring this value prevents downstream safe code
/// from calling the helpers, including through `T: StringBytes`.
/// Keep its path private, and do not expose a value or implement `Default`.
///
/// The token cannot be named outside this crate:
///
/// ```compile_fail,E0603
/// use stringbytes::StringBytes;
///
/// fn convert<T: StringBytes + ?Sized>(bytes: Box<T>) {
///     let _ = bytes.box_into_bytes(stringbytes::sealed::Token);
/// }
/// ```
///
/// The crate-root import is private too:
///
/// ```compile_fail,E0603
/// use stringbytes::StringBytes;
///
/// fn convert<T: StringBytes + ?Sized>(bytes: Box<T>) {
///     let _ = bytes.box_into_bytes(stringbytes::Token);
/// }
/// ```
///
/// Type inference cannot construct one through `Default` either:
///
/// ```compile_fail,E0277
/// use stringbytes::StringBytes;
///
/// fn convert<T: StringBytes + ?Sized>(bytes: Box<T>) {
///     let _ = bytes.box_into_bytes(Default::default());
/// }
/// ```
pub struct Token;

#[cfg(test)]
mod tests {
    use std::rc::Rc;
    use std::sync::Arc;

    use super::{Sealed, Token};
    use crate::StringBytes;

    struct ByteView<'a>(&'a [u8]);

    impl Sealed for ByteView<'_> {}

    impl StringBytes for ByteView<'_> {
        fn as_bytes(&self) -> &[u8] {
            self.0
        }
    }

    #[test]
    fn box_into_bytes_default_copies_bytes() {
        let storage = Box::new(ByteView(b"text"));
        let address = StringBytes::as_bytes(&storage).as_ptr();
        let value = Sealed::box_into_bytes(storage, Token);
        assert_eq!(value, b"text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn rc_into_bytes_default_copies_bytes() {
        let storage = Rc::new(ByteView(b"text"));
        let address = StringBytes::as_bytes(&storage).as_ptr();
        let value = Sealed::rc_into_bytes(storage, Token);
        assert_eq!(value, b"text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn arc_into_bytes_default_copies_bytes() {
        let storage = Arc::new(ByteView(b"text"));
        let address = StringBytes::as_bytes(&storage).as_ptr();
        let value = Sealed::arc_into_bytes(storage, Token);
        assert_eq!(value, b"text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn box_into_string_default_copies_bytes() {
        let storage = Box::new(ByteView(b"text"));
        let address = StringBytes::as_bytes(&storage).as_ptr();
        let value = Sealed::box_into_string(storage, Token).unwrap();
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn box_into_string_default_error_returns_original() {
        let storage = Box::new(ByteView(b"ok\xff"));
        let address = StringBytes::as_bytes(&storage).as_ptr();
        let error = Sealed::box_into_string(storage, Token).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(StringBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(StringBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn rc_into_string_default_copies_bytes() {
        let storage = Rc::new(ByteView(b"text"));
        let address = StringBytes::as_bytes(&storage).as_ptr();
        let value = Sealed::rc_into_string(storage, Token).unwrap();
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn rc_into_string_default_error_returns_original() {
        let storage = Rc::new(ByteView(b"ok\xff"));
        let address = StringBytes::as_bytes(&storage).as_ptr();
        let error = Sealed::rc_into_string(storage, Token).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(StringBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(StringBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn arc_into_string_default_copies_bytes() {
        let storage = Arc::new(ByteView(b"text"));
        let address = StringBytes::as_bytes(&storage).as_ptr();
        let value = Sealed::arc_into_string(storage, Token).unwrap();
        assert_eq!(value, "text");
        assert_ne!(value.as_ptr(), address);
    }

    #[test]
    fn arc_into_string_default_error_returns_original() {
        let storage = Arc::new(ByteView(b"ok\xff"));
        let address = StringBytes::as_bytes(&storage).as_ptr();
        let error = Sealed::arc_into_string(storage, Token).unwrap_err();
        assert_eq!(error.utf8_error().valid_up_to(), 2);
        assert_eq!(error.utf8_error().error_len(), Some(1));
        let value = error.into_inner();
        assert_eq!(StringBytes::as_bytes(&value), b"ok\xff");
        assert_eq!(StringBytes::as_bytes(&value).as_ptr(), address);
    }
}
