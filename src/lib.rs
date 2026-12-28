#[cfg(not(feature = "bindgen"))]
pub mod code;

pub mod ctr;
pub mod structures;

pub use saffi;
pub use saffi::salloc;

#[cfg(any(debug_assertions, feature = "bindgen"))]
pub mod cbindgen {
  use crate::ctr::next::*;

  macro_rules! bindgen {
    (
      $(
        $name:ident
      ),*
    ) => {
      pastey::paste! {
        $(
          #[unsafe(no_mangle)]
          pub unsafe extern "C" fn [< _sart_filler_echo_ $name:lower >](s: $name) -> $name {
            s
          }
        )*
      }
    };
  }

  bindgen! {
    RawVMTaskState,
    RawVMThread
  }
}
