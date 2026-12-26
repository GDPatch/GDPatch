// #[cfg(feature = "gdnative")]
// compile_error!("GDNative isn't implemented yet");
//
// #[cfg(any(
//     all(not(feature = "gdnative"), not(feature = "gdextension")),
//     all(feature = "gdnative", feature = "gdextension")
// ))]
// compile_error!("exactly one of the gdnative or gdextension features must be enabled");

#[cfg(not(feature = "gdextension"))]
compile_error!("GDExtension is the only currently supported target");

#[cfg(feature = "gdextension")]
mod gdextension;

#[cfg(feature = "gdextension")]
use gdextension as imp;

mod buffer;
pub use self::buffer::GodotBuffer;

mod raw_bindings;
pub use self::raw_bindings::{ConverterError, ConverterImpl, RawGDClass, WalkerImpl};

mod allocator;
pub use self::allocator::GodotAllocator;
