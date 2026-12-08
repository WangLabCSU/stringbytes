# stringbytes

[<img alt="github" src="https://img.shields.io/badge/github-WangLabCSU/stringbytes-8da0cb?style=for-the-badge&labelColor=555555&logo=github" height="20">](https://github.com/WangLabCSU/stringbytes)
[<img alt="crates.io" src="https://img.shields.io/crates/v/stringbytes.svg?style=for-the-badge&color=fc8d62&logo=rust" height="20">](https://crates.io/crates/stringbytes)
[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-stringbytes-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" height="20">](https://docs.rs/stringbytes)
[<img alt="build status" src="https://img.shields.io/github/actions/workflow/status/WangLabCSU/stringbytes/ci.yml?branch=main&style=for-the-badge" height="20">](https://github.com/WangLabCSU/stringbytes/actions?query=branch%3Amain)

<!-- Generated from src/lib.rs. Edit the crate documentation there, then run cargo rdme. -->

<!-- cargo-rdme start -->

`stringbytes` provides traits for string and byte storage.

[`AsBytes`](https://docs.rs/stringbytes/latest/stringbytes/trait.AsBytes.html) provides byte access and conversions for both byte buffers and
strings. [`AsStr`](https://docs.rs/stringbytes/latest/stringbytes/trait.AsStr.html) provides direct string access and conversions for string
types. Both support borrowed, owned, and shared storage.
[`IntoCow`](https://docs.rs/stringbytes/latest/stringbytes/into_cow/trait.IntoCow.html) converts storage into a borrowed or owned [`Cow`](https://doc.rust-lang.org/stable/alloc/borrow/enum.Cow.html).

## Choosing a bound

Use [`AsBytes`](https://docs.rs/stringbytes/latest/stringbytes/trait.AsBytes.html) for byte buffers and strings:

```rust
use stringbytes::{AsBytes, Utf8Error};

fn print_text<T: AsBytes>(value: T) -> Result<(), Utf8Error> {
    println!("{}", value.try_borrow_str()?);
    Ok(())
}

print_text(b"hello".to_vec())?;
print_text(String::from("hello"))?;
```

Use [`AsStr`](https://docs.rs/stringbytes/latest/stringbytes/trait.AsStr.html) for string types:

```rust
use std::sync::Arc;
use stringbytes::AsStr;

fn print_text<T: AsStr>(value: T) {
    println!("{}", value.as_str());
}

print_text("hello");
print_text(Arc::new(String::from("hello")));
```

Use [`IntoCow`](https://docs.rs/stringbytes/latest/stringbytes/into_cow/trait.IntoCow.html) to preserve borrowed storage when converting:

```rust
use std::borrow::Cow;
use stringbytes::IntoCow;

fn into_storage<'a, T: IntoCow + 'a>(value: T) -> Cow<'a, T::Borrowed> {
    value.into_cow()
}

assert!(matches!(into_storage("hello"), Cow::Borrowed("hello")));
assert!(matches!(into_storage(String::from("hello")), Cow::Owned(_)));
```

See the supported types for [`AsBytes`](https://docs.rs/stringbytes/latest/stringbytes/trait.AsBytes.html#foreign-impls),
[`AsStr`](https://docs.rs/stringbytes/latest/stringbytes/trait.AsStr.html#foreign-impls), and [`IntoCow`](https://docs.rs/stringbytes/latest/stringbytes/into_cow/trait.IntoCow.html#foreign-impls).

Implementations expose a consistent byte sequence. Byte conversions and
successful checked string conversions preserve that sequence.
Consuming conversions reuse allocations where possible.

String types skip UTF-8 validation even through an [`AsBytes`](https://docs.rs/stringbytes/latest/stringbytes/trait.AsBytes.html) bound.
Lossy conversions follow the same behavior as [`String::from_utf8_lossy`](https://doc.rust-lang.org/stable/alloc/string/struct.String.html#method.from_utf8_lossy)
and may change the bytes.

## Features

Enable `simd` to use SIMD-accelerated UTF-8 validation where supported.
This feature is disabled by default. Both configurations return the same
[`Utf8Error`](https://docs.rs/stringbytes/latest/stringbytes/error/struct.Utf8Error.html) and [`FromUtf8Error`](https://docs.rs/stringbytes/latest/stringbytes/error/struct.FromUtf8Error.html) types.

## Examples

### `[u8; N]`

```rust
use stringbytes::AsBytes;

let bytes = *b"hi\xff";
assert_eq!(bytes.as_bytes(), b"hi\xff");

// Failed UTF-8 conversion returns the original array.
let error = bytes.try_into_string().unwrap_err();
assert_eq!(error.utf8_error().valid_up_to(), 2);
let original: [u8; 3] = error.into_inner();
assert_eq!(original, *b"hi\xff");
```

### `&[u8]`

```rust
use std::borrow::Cow;
use stringbytes::{AsBytes, IntoCow};

let bytes: &[u8] = b"hello";
assert_eq!(bytes.as_bytes(), b"hello");

// Validate UTF-8 and borrow a string slice without copying.
assert_eq!(bytes.try_borrow_str()?, "hello");

// Lossy conversion borrows valid UTF-8 and replaces invalid UTF-8 as needed.
assert!(matches!(bytes.to_string_lossy(), Cow::Borrowed("hello")));
let invalid: &[u8] = b"he\xfflo";
assert_eq!(invalid.to_string_lossy(), "he�lo");

// Keep the byte slice borrowed, including when it contains invalid UTF-8.
let borrowed: Cow<'_, [u8]> = invalid.into_cow();
assert!(matches!(borrowed, Cow::Borrowed(_)));
assert!(std::ptr::eq(borrowed.as_ref(), invalid));

```

### `Vec<u8>`

```rust
use stringbytes::AsBytes;

let bytes = b"hello".to_vec();
let address = bytes.as_ptr();

// Validate UTF-8 and transfer the vector's allocation to the string.
let string = bytes.try_into_string()?;
assert_eq!(string, "hello");
assert_eq!(string.as_ptr(), address);

// Convert back to bytes, keeping the same allocation.
let bytes = AsBytes::into_bytes(string);
assert_eq!(bytes, b"hello");
assert_eq!(bytes.as_ptr(), address);

```

### `Cow<'_, [u8]>`

```rust
use std::borrow::Cow;
use stringbytes::AsBytes;

let source: &[u8] = b"hello";
let borrowed: Cow<'_, [u8]> = source.into();
assert!(std::ptr::eq(borrowed.as_bytes(), source));

// An owned Cow transfers its vector's allocation when consumed.
let buffer = source.to_vec();
let address = buffer.as_ptr();
let owned: Cow<'_, [u8]> = buffer.into();
let bytes = owned.into_bytes();
assert_eq!(bytes, b"hello");
assert_eq!(bytes.as_ptr(), address);
```

### `Box<[u8]>`

```rust
use stringbytes::AsBytes;

let bytes = Box::<[u8]>::from("hello".as_bytes());

// Borrow the bytes as a string slice without copying.
assert_eq!(bytes.try_borrow_str()?, "hello");

// Copy the bytes, keeping the original value.
assert_eq!(bytes.try_to_string()?, "hello");

// Consume the box and reuse its allocation.
assert_eq!(bytes.try_into_string()?, "hello");
```

### `Rc<Vec<u8>>`

```rust
use std::rc::Rc;
use stringbytes::AsBytes;

let storage = Rc::new(b"hello".to_vec());
let address = storage.as_ptr();

// Another owner keeps the buffer in use, so conversion copies the bytes.
let shared = Rc::clone(&storage);
let copied = shared.into_bytes();
assert_eq!(copied, b"hello");
assert_ne!(copied.as_ptr(), address);

// The last strong owner can transfer the vector's allocation.
let bytes = storage.into_bytes();
assert_eq!(bytes, b"hello");
assert_eq!(bytes.as_ptr(), address);
```

### `IoSlice<'_>`

```rust
use std::io::IoSlice;
use stringbytes::AsBytes;

let mut view = IoSlice::new(b"prefix:hello");
view.advance(7);

// Access and conversions use the remaining portion of the view.
assert_eq!(view.as_bytes(), b"hello");
assert_eq!(view.try_borrow_str()?, "hello");
```

### `IoSliceMut<'_>`

```rust
use std::io::IoSliceMut;
use stringbytes::AsBytes;

let mut buffer = *b"hello";
let mut view = IoSliceMut::new(&mut buffer);
view[0] = b'H';
assert_eq!(view.as_bytes(), b"Hello");

// Consuming the view copies its bytes; the original buffer remains available.
let bytes = view.into_bytes();
assert_eq!(bytes, b"Hello");
assert_eq!(buffer, *b"Hello");
```

### `&str`

```rust
use stringbytes::AsStr;

let text: &str = "hello";

// Copy the borrowed string without checking UTF-8 again.
let string = text.into_string();
assert_eq!(string, text);
```

### `String`

```rust
use stringbytes::{AsBytes, AsStr};

let string = String::from("hello");
let address = string.as_ptr();
let capacity = string.capacity();

// Copy the bytes, keeping the string available.
let bytes = string.to_bytes();
assert_eq!(bytes, b"hello");

// Consume the string, keeping its allocation and capacity.
let string = string.into_string();
assert_eq!(string, "hello");
assert_eq!(string.as_ptr(), address);
assert_eq!(string.capacity(), capacity);
```

### `Cow<'_, str>`

```rust
use std::borrow::Cow;
use stringbytes::AsStr;

let borrowed: Cow<'_, str> = Cow::Borrowed("hello");
assert_eq!(borrowed.as_str(), "hello");
assert_eq!(borrowed.into_string(), "hello");

// An owned Cow keeps its string's buffer without checking UTF-8 again.
let buffer = String::from("hello");
let address = buffer.as_ptr();
let owned: Cow<'_, str> = buffer.into();
let string = owned.into_string();
assert_eq!(string, "hello");
assert_eq!(string.as_ptr(), address);
```

### `Arc<String>`

```rust
use std::sync::Arc;
use stringbytes::AsStr;

let storage = Arc::new(String::from("hello"));
let address = storage.as_ptr();
assert_eq!(AsStr::as_str(&storage), "hello");

// A single strong owner can transfer the inner string's buffer.
let string = storage.into_string();
assert_eq!(string, "hello");
assert_eq!(string.as_ptr(), address);
```

### `&CStr`

```rust
use stringbytes::AsBytes;

let text = c"hello";

// C strings expose their contents without the trailing NUL.
assert_eq!(text.try_borrow_str()?, "hello");

// CStr::to_bytes borrows a slice; the trait method copies into a vector.
let bytes: Vec<u8> = AsBytes::to_bytes(text);
assert_eq!(bytes, b"hello");
```

### `CString`

```rust
use std::ffi::CString;
use stringbytes::AsBytes;

let text = CString::from(c"hello");
let address = text.as_bytes().as_ptr();

// Validate UTF-8 and transfer the buffer, excluding the trailing NUL.
let string = text.try_into_string()?;
assert_eq!(string, "hello");
assert_eq!(string.as_ptr(), address);

// C strings may also contain invalid UTF-8.
let text = CString::from(c"he\xfflo");
assert_eq!(text.into_string_lossy(), "he�lo");
```

### `Cow<'_, CStr>`

```rust
use std::borrow::Cow;
use std::ffi::CStr;
use stringbytes::AsBytes;

let text: Cow<'_, CStr> = c"he\xfflo".into();
assert_eq!(text.as_bytes(), b"he\xfflo");

// A failed conversion keeps the borrowed C string, including its terminator.
let error = text.try_into_string().unwrap_err();
let original = error.into_inner();
assert!(matches!(original, Cow::Borrowed(_)));
assert_eq!(original.to_bytes_with_nul(), b"he\xfflo\0");
```

<!-- cargo-rdme end -->
