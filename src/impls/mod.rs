mod bytes;
mod pointer;
mod str;

// Implement Sealed for a sized storage type, moving out its value when ownership
// allows. Generic parameters use the same bracket syntax as impl_as_bytes.
// String conversions validate before calling these byte conversions so an
// error can retain the original pointer, even when it has only one owner.
// Qualified paths avoid requiring AsBytes, Rc, or Arc imports at call sites.
macro_rules! impl_sealed_for_sized {
    ($(#[$attr:meta])* [$($($generics:tt)+)?]; $storage:ty) => {
        $(#[$attr])*
        impl $(<$($generics)+>)? $crate::Sealed for $storage {
            /// Moves out the boxed value and uses [`into_bytes`](crate::AsBytes::into_bytes).
            #[inline]
            fn box_into_bytes(self: Box<Self>, _: $crate::Token) -> Vec<u8> {
                $crate::AsBytes::into_bytes(*self)
            }

            /// Uses [`into_bytes`](crate::AsBytes::into_bytes) when this is
            /// the only strong owner, or [`to_bytes`](crate::AsBytes::to_bytes)
            /// when the value is shared.
            #[inline]
            fn rc_into_bytes(self: std::rc::Rc<Self>, _: $crate::Token) -> Vec<u8> {
                match std::rc::Rc::try_unwrap(self) {
                    Ok(value) => $crate::AsBytes::into_bytes(value),
                    Err(shared) => $crate::AsBytes::to_bytes(&*shared),
                }
            }

            /// Uses [`into_bytes`](crate::AsBytes::into_bytes) when this is
            /// the only strong owner, or [`to_bytes`](crate::AsBytes::to_bytes)
            /// when the value is shared.
            #[inline]
            fn arc_into_bytes(self: std::sync::Arc<Self>, _: $crate::Token) -> Vec<u8> {
                match std::sync::Arc::try_unwrap(self) {
                    Ok(value) => $crate::AsBytes::into_bytes(value),
                    Err(shared) => $crate::AsBytes::to_bytes(&*shared),
                }
            }
        }
    };
    ($(#[$attr:meta])* $storage:ty) => {
        $crate::impls::impl_sealed_for_sized!($(#[$attr])* []; $storage);
    };
}

// Attributes document the AsBytes implementation. Pointer conversion
// overrides belong to the Sealed implementation in each type's module.
// Generic parameters go in brackets before the type,
// as in [const N: usize]; [u8; N].
macro_rules! impl_as_bytes {
    ($(#[$attr:meta])* [$($($generics:tt)+)?]; $storage:ty { $($methods:item)* }) => {
        $(#[$attr])*
        impl $(<$($generics)+>)? $crate::AsBytes for $storage {
            $($methods)*
        }
    };
    ($(#[$attr:meta])* $storage:ty { $($methods:item)* }) => {
        $crate::impls::impl_as_bytes!($(#[$attr])* []; $storage { $($methods)* });
    };
}

// Import shared macros explicitly so child module order does not matter.
use impl_as_bytes;
use impl_sealed_for_sized;
