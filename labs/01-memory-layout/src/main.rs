//! Lab 01 — memory layout of Rust types.
//!
//! Run:   cargo run -p memory-layout
//! Deep:  cargo +nightly rustc -p memory-layout -- -Zprint-type-sizes

use std::mem::{align_of, offset_of, size_of, size_of_val};
use std::num::NonZeroU32;

/// Print size + alignment of a type.
macro_rules! layout {
    ($($t:ty),+ $(,)?) => {
        $(println!("{:<8} size={:>3}    align={:>3}", stringify!($t), size_of::<$t>(), align_of::<$t>()); )+
    };
}

/// Print each field's offset of a struct.
macro_rules! fields {
    ($t:ty { $($f:ident),+ $(,)? }) => {{
        layout!($t);
        $( println!(".{:<4} offset={:>3}", stringify!($f), offset_of!($t, $f)); )+
    }};
}

/// Dump the raw bytes of any value
fn bytes_of<T>(v: &T) -> &[u8] {
    unsafe { std::slice::from_raw_parts(v as *const T as *const u8, size_of::<T>()) }
}

// ---------- structs ----------

struct RustOrder {
    a: u8,
    b: u32,
    c: u16,
}

struct RustOrderThreeBytes {
    a: u8,
    b: u8,
    c: u8,
}

struct RustOrderU16AndU8 {
    a: u16,
    b: u8,
}

struct RustOrderU64AndU8 {
    a: u64,
    b: u8,
}

#[repr(C)]
struct COrder {
    a: u8,
    b: u32,
    c: u16,
}

#[repr(C, packed)]
struct Packed {
    a: u8,
    b: u32,
    c: u16,
}

#[repr(C, align(64))]
struct CacheLine {
    counter: u64,
}

struct Zst;

// ---------- enums ----------

enum Fieldless {
    A,
    B,
    C,
}

#[repr(u32)]
enum FieldlessU32 {
    A,
    B,
}

enum WithData {
    Small(u8),
    Big(u64),
}

trait Speak {
    fn speak(&self);
}

fn main() {
    println!("\n=== primitives ===\n");
    layout!(u8, u16, u32, u64, u128, usize, f64, bool, char, ());

    println!("\n\n== structs: rust order & padding ==\n");
    fields!(RustOrder { a, b, c });
    fields!(RustOrderThreeBytes { a, b, c });
    fields!(RustOrderU16AndU8 { a, b });
    fields!(RustOrderU64AndU8 { a, b });

    println!("\n\n== structs: field order & padding ==\n");
    fields!(RustOrder { a, b, c });
    fields!(COrder { a, b, c });
    fields!(Packed { a, b, c });
    layout!(CacheLine, Zst, [u8; 0], [u32; 3], (u8, u32));

    println!("\n\n== enums & niche optimization ==\n");
    layout!(Fieldless, FieldlessU32, WithData);
    layout!(&u64, Option<&u64>, Box<u64>, Option<Box<u64>>);
    layout!(u32, Option<u32>, NonZeroU32, Option<NonZeroU32>);
    layout!(bool, Option<bool>, Option<Option<bool>>, char, Option<char>);

    println!("\n\n== pointers: thin vs fat ==\n");
    layout!(
        *const u8,
        &[u8],
        &str,
        &dyn Speak,
        Box<dyn Speak>,
        Box<[u8]>
    );

    println!("\n\n== smart pointers & collections (stack part only) ==\n");
    layout!(
        Vec<u8>,
        String,
        Box<u8>,
        std::rc::Rc<u8>,
        std::sync::Arc<u8>
    );

    let v: Vec<u64> = vec![1, 2, 3];
    println!(
        "Vec<u64> with 3 elems: stack={} bytes, heap={} bytes (capacity {})",
        size_of_val(&v),
        v.capacity() * size_of::<u64>(),
        v.capacity()
    );

    println!("\n\n== raw bytes / endianness ==\n");
    let x: u32 = 0x1122_3344;
    println!("0x11223344 as bytes: {:02x?}", bytes_of(&x));
    let arr: [u16; 3] = [1, 2, 3];
    println!("[1u16, 2, 3]   as bytes: {:02x?}", bytes_of(&arr));
}
