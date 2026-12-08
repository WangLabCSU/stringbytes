// These types implement AsStr because they guarantee UTF-8. Checked AsBytes
// conversions reuse their AsStr methods instead of validating the bytes again.
// Pointer conversions use the borrowed string override before taking ownership,
// so they skip validation too while retaining the original pointer on errors
// for byte types.
// into_string_lossy uses to_string_lossy's fast path; AsStr::into_string's
// default follows the byte conversion rules without validating UTF-8.

mod slice;
mod string;

mod cow_str;
mod cow_string;
