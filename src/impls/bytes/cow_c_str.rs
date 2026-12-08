use std::borrow::Cow;
use std::ffi::CStr;

use crate::impls::{impl_as_bytes, impl_sealed_for_sized};

// CStr and CString convert into Cow<CStr> through std's Into implementations.
// Give both variants the same byte access as the underlying C string.
impl_as_bytes!(
    /// Exposes either variant's bytes without the trailing NUL.
    ///
    /// Consuming byte and string conversions reuse an owned C string's allocation
    /// or copy a borrowed C string's contents, excluding the terminator.
    /// Checked and lossy string conversions validate UTF-8. A failed consuming
    /// conversion retains the original variant, including its trailing NUL.
    Cow<'_, CStr> {
        /// Borrows the contents without the trailing NUL.
        #[inline]
        fn as_bytes(&self) -> &[u8] {
            self.as_ref().to_bytes()
        }

        /// Reuses an owned C string's buffer or copies the borrowed contents.
        #[inline]
        fn into_bytes(self) -> Vec<u8> {
            match self {
                // Copy only the exposed bytes; the vector needs no terminator.
                Cow::Borrowed(value) => value.to_bytes().to_vec(),
                Cow::Owned(value) => value.into_bytes(),
            }
        }
    }
);

impl_sealed_for_sized!(Cow<'_, CStr>);

/// Returns this [`Cow`](std::borrow::Cow) unchanged, including its trailing NUL.
impl crate::IntoCow for Cow<'_, CStr> {
    type Borrowed = CStr;

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, CStr>
    where
        Self: 'a,
    {
        self
    }
}

/// Borrows the referenced contents without copying.
impl crate::IntoCow for &Cow<'_, CStr> {
    type Borrowed = CStr;

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(Cow::as_ref(self))
    }
}

/// Borrows the referenced contents without copying.
impl crate::IntoCow for &mut Cow<'_, CStr> {
    type Borrowed = CStr;

    #[inline]
    fn into_cow<'a>(self) -> Cow<'a, Self::Borrowed>
    where
        Self: 'a,
    {
        Cow::Borrowed(Cow::as_ref(self))
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::{Borrow, Cow};
    use std::ffi::{CStr, CString};

    use crate::{AsBytes, IntoCow};

    #[test]
    fn as_bytes_borrowed_excludes_nul() {
        let source = CString::from(c"a\xff");
        let value: Cow<'_, CStr> = Cow::Borrowed(&source);
        let bytes = AsBytes::as_bytes(&value);
        assert_eq!(bytes, b"a\xff");
        assert!(std::ptr::eq(bytes, source.as_bytes()));
        assert_eq!(value.to_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn as_bytes_owned_excludes_nul() {
        let value: Cow<'_, CStr> = Cow::Owned(CString::from(c"a\xff"));
        let bytes = AsBytes::as_bytes(&value);
        assert_eq!(bytes, b"a\xff");
        assert!(std::ptr::eq(bytes, AsBytes::as_bytes(&value)));
        assert_eq!(value.to_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn as_bytes_borrowed_matches_deref() {
        let value: Cow<'_, CStr> = Cow::Borrowed(c"a\xff");
        let target: &CStr = std::ops::Deref::deref(&value);
        assert_eq!(AsBytes::as_bytes(target), b"a\xff");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&value),
            AsBytes::as_bytes(target)
        ));
    }

    #[test]
    fn as_bytes_owned_matches_deref() {
        let value: Cow<'_, CStr> = Cow::Owned(CString::from(c"a\xff"));
        let target: &CStr = std::ops::Deref::deref(&value);
        assert_eq!(AsBytes::as_bytes(target), b"a\xff");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&value),
            AsBytes::as_bytes(target)
        ));
    }

    #[test]
    fn to_bytes_copies_contents_without_nul() {
        let value: Cow<'_, CStr> = Cow::Owned(CString::from(c"a\xff"));
        let bytes = AsBytes::to_bytes(&value);
        assert_eq!(bytes, b"a\xff");
        assert_ne!(bytes.as_ptr(), AsBytes::as_bytes(&value).as_ptr());
        assert_eq!(value.to_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn into_bytes_borrowed_copies_contents_without_nul() {
        let source = CString::from(c"a\xff");
        let value: Cow<'_, CStr> = Cow::Borrowed(&source);
        let bytes = AsBytes::into_bytes(value);
        assert_eq!(bytes, b"a\xff");
        assert_ne!(bytes.as_ptr(), source.as_bytes().as_ptr());
        assert_eq!(source.as_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn into_bytes_owned_reuses_buffer_without_nul() {
        let source = CString::from(c"a\xff");
        let address = source.as_bytes().as_ptr();
        let value: Cow<'_, CStr> = Cow::Owned(source);
        let bytes = AsBytes::into_bytes(value);
        assert_eq!(bytes, b"a\xff");
        assert_eq!(bytes.as_ptr(), address);
    }

    #[test]
    fn into_cow_shared_reference_borrows_contents() {
        let source: Cow<'_, CStr> = Cow::Owned(CString::from(c"a\xff"));
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, CStr> = IntoCow::into_cow(&source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_mutable_reference_borrows_contents() {
        let mut source: Cow<'_, CStr> = Cow::Owned(CString::from(c"a\xff"));
        let address = AsBytes::as_bytes(&source).as_ptr();
        let value: Cow<'_, CStr> = IntoCow::into_cow(&mut source);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert_eq!(AsBytes::as_bytes(value.as_ref()), b"a\xff");
        assert_eq!(AsBytes::as_bytes(value.as_ref()).as_ptr(), address);
    }

    #[test]
    fn into_cow_borrowed_preserves_slice_and_nul() {
        let source = CString::from(c"a\xff");
        let storage: Cow<'_, CStr> = Cow::Borrowed(&source);
        let value: Cow<'_, CStr> = IntoCow::into_cow(storage);
        assert!(matches!(value, Cow::Borrowed(_)));
        assert!(std::ptr::eq(value.as_ref(), source.as_c_str()));
        assert_eq!(value.to_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn into_cow_owned_preserves_allocation_and_nul() {
        let source = CString::from(c"a\xff");
        let address = source.as_ptr();
        let storage: Cow<'_, CStr> = Cow::Owned(source);
        let value: Cow<'_, CStr> = IntoCow::into_cow(storage);
        assert!(matches!(value, Cow::Owned(_)));
        assert_eq!(value.as_ptr(), address);
        assert_eq!(value.to_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn try_borrow_str_borrows_valid_utf8_without_nul() {
        let value: Cow<'_, CStr> = Cow::Borrowed(c"étext");
        let text = AsBytes::try_borrow_str(&value).unwrap();
        assert_eq!(text, "étext");
        assert!(std::ptr::eq(text.as_bytes(), AsBytes::as_bytes(&value)));
    }

    #[test]
    fn try_borrow_str_reports_invalid_utf8() {
        let value: Cow<'_, CStr> = Cow::Owned(CString::from(c"a\xff"));
        let error = AsBytes::try_borrow_str(&value).unwrap_err();
        assert_eq!(error.valid_up_to(), 1);
        assert_eq!(error.error_len(), Some(1));
        assert_eq!(value.to_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn try_to_string_copies_valid_utf8_without_nul() {
        let value: Cow<'_, CStr> = Cow::Owned(CString::from(c"étext"));
        let text = AsBytes::try_to_string(&value).unwrap();
        assert_eq!(text, "étext");
        assert_ne!(text.as_ptr(), AsBytes::as_bytes(&value).as_ptr());
        assert_eq!(value.to_bytes_with_nul(), "étext\0".as_bytes());
    }

    #[test]
    fn try_to_string_reports_invalid_utf8_without_changing_storage() {
        let value: Cow<'_, CStr> = Cow::Owned(CString::from(c"a\xff"));
        let address = AsBytes::as_bytes(&value).as_ptr();
        let error = AsBytes::try_to_string(&value).unwrap_err();
        assert_eq!(error.valid_up_to(), 1);
        assert_eq!(error.error_len(), Some(1));
        assert_eq!(value.to_bytes_with_nul(), b"a\xff\0");
        assert_eq!(AsBytes::as_bytes(&value).as_ptr(), address);
    }

    #[test]
    fn to_string_lossy_borrows_valid_utf8_without_nul() {
        let value: Cow<'_, CStr> = Cow::Owned(CString::from(c"étext"));
        let text = AsBytes::to_string_lossy(&value);
        assert!(matches!(text, Cow::Borrowed(_)));
        assert_eq!(text, "étext");
        assert!(std::ptr::eq(text.as_bytes(), AsBytes::as_bytes(&value)));
    }

    #[test]
    fn to_string_lossy_replaces_invalid_utf8_without_nul() {
        let value: Cow<'_, CStr> = Cow::Borrowed(c"a\xff");
        let text = AsBytes::to_string_lossy(&value);
        assert!(matches!(text, Cow::Owned(_)));
        assert_eq!(text, "a�");
    }

    #[test]
    fn try_into_string_borrowed_copies_valid_utf8_without_nul() {
        let source = CString::from(c"étext");
        let value: Cow<'_, CStr> = Cow::Borrowed(&source);
        let text = AsBytes::try_into_string(value).unwrap();
        assert_eq!(text, "étext");
        assert_ne!(text.as_ptr(), source.as_bytes().as_ptr());
        assert_eq!(source.as_bytes_with_nul(), "étext\0".as_bytes());
    }

    #[test]
    fn try_into_string_owned_reuses_buffer_without_nul() {
        let source = CString::from(c"étext");
        let address = source.as_bytes().as_ptr();
        let value: Cow<'_, CStr> = Cow::Owned(source);
        let text = AsBytes::try_into_string(value).unwrap();
        assert_eq!(text, "étext");
        assert_eq!(text.as_ptr(), address);
    }

    #[test]
    fn try_into_string_borrowed_error_returns_original_borrow() {
        let source = CString::from(c"a\xff");
        let value: Cow<'_, CStr> = Cow::Borrowed(&source);
        let error = AsBytes::try_into_string(value).unwrap_err();
        assert_eq!(error.as_bytes(), b"a\xff");
        assert_eq!(error.utf8_error().valid_up_to(), 1);
        let Cow::Borrowed(original) = error.into_inner() else {
            panic!("expected the original borrowed C string");
        };
        assert!(std::ptr::eq(original, source.as_c_str()));
        assert_eq!(original.to_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn try_into_string_owned_error_returns_original_buffer() {
        let source = CString::from(c"a\xff");
        let address = source.as_bytes().as_ptr();
        let value: Cow<'_, CStr> = Cow::Owned(source);
        let error = AsBytes::try_into_string(value).unwrap_err();
        assert_eq!(error.as_bytes(), b"a\xff");
        assert_eq!(error.utf8_error().valid_up_to(), 1);
        let Cow::Owned(original) = error.into_inner() else {
            panic!("expected the original owned C string");
        };
        assert_eq!(original.as_bytes().as_ptr(), address);
        assert_eq!(original.as_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn into_string_lossy_valid_utf8_reuses_owned_buffer() {
        let source = CString::from(c"étext");
        let address = source.as_bytes().as_ptr();
        let value: Cow<'_, CStr> = Cow::Owned(source);
        let text = AsBytes::into_string_lossy(value);
        assert_eq!(text, "étext");
        assert_eq!(text.as_ptr(), address);
    }

    #[test]
    fn into_string_lossy_replaces_invalid_utf8_without_nul() {
        let value: Cow<'_, CStr> = Cow::Owned(CString::from(c"a\xff"));
        let text = AsBytes::into_string_lossy(value);
        assert_eq!(text, "a�");
    }

    #[test]
    fn borrow_borrowed_exposes_same_slice() {
        let source = CString::from(c"a\xff");
        let value: Cow<'_, CStr> = Cow::Borrowed(&source);
        let borrowed: &CStr = value.borrow();
        assert_eq!(AsBytes::as_bytes(borrowed), b"a\xff");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&value),
            AsBytes::as_bytes(borrowed)
        ));
    }

    #[test]
    fn borrow_owned_exposes_same_slice() {
        let value: Cow<'_, CStr> = Cow::Owned(CString::from(c"a\xff"));
        let borrowed: &CStr = value.borrow();
        assert_eq!(AsBytes::as_bytes(borrowed), b"a\xff");
        assert!(std::ptr::eq(
            AsBytes::as_bytes(&value),
            AsBytes::as_bytes(borrowed)
        ));
    }

    #[test]
    fn to_owned_borrowed_preserves_contents_and_nul() {
        let source: Cow<'_, CStr> = Cow::Borrowed(c"a\xff");
        let value: Cow<'_, CStr> = ToOwned::to_owned(&source);
        assert_eq!(AsBytes::as_bytes(&value), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
        assert_eq!(value.to_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn to_owned_owned_preserves_contents_and_nul() {
        let source: Cow<'_, CStr> = Cow::Owned(CString::from(c"a\xff"));
        let value: Cow<'_, CStr> = ToOwned::to_owned(&source);
        assert_eq!(AsBytes::as_bytes(&value), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
        assert_eq!(value.to_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn clone_into_borrowed_replaces_contents_and_nul() {
        let source: Cow<'_, CStr> = Cow::Borrowed(c"a\xff");
        let mut value: Cow<'_, CStr> = Cow::Owned(CString::from(c"old"));
        ToOwned::clone_into(&source, &mut value);
        assert_eq!(AsBytes::as_bytes(&value), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
        assert_eq!(value.to_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn clone_into_owned_replaces_contents_and_nul() {
        let source: Cow<'_, CStr> = Cow::Owned(CString::from(c"a\xff"));
        let mut value: Cow<'_, CStr> = Cow::Owned(CString::from(c"old"));
        ToOwned::clone_into(&source, &mut value);
        assert_eq!(AsBytes::as_bytes(&value), b"a\xff");
        assert_eq!(AsBytes::as_bytes(&source), b"a\xff");
        assert_eq!(value.to_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn into_owned_borrowed_preserves_bytes_and_nul() {
        let source = CString::from(c"a\xff");
        let value: Cow<'_, CStr> = Cow::Borrowed(&source);
        let owned: CString = value.into_owned();
        assert_eq!(AsBytes::as_bytes(&owned), b"a\xff");
        assert_ne!(owned.as_ptr(), source.as_ptr());
        assert_eq!(owned.as_bytes_with_nul(), b"a\xff\0");
    }

    #[test]
    fn into_owned_owned_preserves_bytes_and_allocation() {
        let source = CString::from(c"a\xff");
        let address = source.as_ptr();
        let value: Cow<'_, CStr> = Cow::Owned(source);
        let owned: CString = value.into_owned();
        assert_eq!(AsBytes::as_bytes(&owned), b"a\xff");
        assert_eq!(owned.as_ptr(), address);
        assert_eq!(owned.as_bytes_with_nul(), b"a\xff\0");
    }
}
