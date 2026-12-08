mod reference;
mod reference_mut;

mod arc;
mod boxed;
mod rc;

// A blanket Deref implementation could expose different bytes on each call.
// Limit delegation to the pointer types below.
macro_rules! impl_as_bytes_for_pointer {
    ($(#[$attr:meta])* $pointer:ty { $($methods:item)* }) => {
        $crate::impls::impl_sealed_for_sized!([T: $crate::AsBytes + ?Sized]; $pointer);

        $(#[$attr])*
        impl<T: $crate::AsBytes + ?Sized> $crate::AsBytes for $pointer {
            /// Borrows the bytes exposed by the pointed-to value.
            #[inline]
            fn as_bytes(&self) -> &[u8] {
                // Call T's implementation to avoid recursing through this wrapper.
                T::as_bytes(&**self)
            }

            /// Copies the pointed-to value's bytes, leaving it unchanged.
            #[inline]
            fn to_bytes(&self) -> Vec<u8> {
                T::to_bytes(&**self)
            }

            $($methods)*

            /// Borrows a string slice using the pointed-to value's UTF-8 checks.
            ///
            /// # Errors
            ///
            /// Returns [`Utf8Error`](crate::Utf8Error) if the bytes are not valid UTF-8.
            #[inline]
            fn try_borrow_str(&self) -> Result<&str, $crate::Utf8Error> {
                // Preserve T's fast path for text that is already valid UTF-8.
                T::try_borrow_str(&**self)
            }

            /// Copies a string using the pointed-to value's UTF-8 checks.
            ///
            /// # Errors
            ///
            /// Returns [`Utf8Error`](crate::Utf8Error) for invalid UTF-8,
            /// without copying the bytes.
            #[inline]
            fn try_to_string(&self) -> Result<String, $crate::Utf8Error> {
                T::try_to_string(&**self)
            }

            /// Converts the pointed-to value lossily without consuming it.
            ///
            /// Valid UTF-8 is borrowed; invalid UTF-8 produces an owned string.
            #[inline]
            fn to_string_lossy(&self) -> Cow<'_, str> {
                T::to_string_lossy(&**self)
            }
        }
    };
}

use impl_as_bytes_for_pointer;
