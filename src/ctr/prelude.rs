pub use mixedradix::{MixedRadixStructure, mixedradix};
pub use std::{
  any::Any,
  hint::unreachable_unchecked,
  io::{Cursor, Read, Result, Write},
  mem::transmute,
  ops::{Deref, DerefMut},
  ptr,
};

#[repr(transparent)]
pub struct Packed<T>(pub T);

impl<T: Clone> Clone for Packed<T> {
  fn clone(&self) -> Self {
    Self(self.0.clone())
  }
}
impl<T: Copy> Copy for Packed<T> {}
impl<T> Deref for Packed<T> {
  type Target = T;
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}
impl<T> DerefMut for Packed<T> {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.0
  }
}

pub const MAX_INST_SIZE: usize = 64;

pub trait Encodable: Sized {
  const ENCODED_SIZE: usize;

  fn encode<T: Write + ?Sized>(&self, buf: &mut T) -> Result<()>;

  fn decode<T: Read>(rea: &mut T) -> Result<Option<Self>> {
    let mut data = [0; MAX_INST_SIZE];
    rea.read_exact(&mut data[..Self::ENCODED_SIZE])?;

    Ok(unsafe { Self::decode_fast_safe(&mut data.as_ptr()) })
  }

  unsafe fn decode_fast(pc: &mut *const u8) -> Self {
    unsafe { Self::decode_fast_safe(pc).unwrap_unchecked() }
  }

  unsafe fn decode_fast_safe(pc: &mut *const u8) -> Option<Self>;
}
pub trait VMInstruction: Encodable + Any {}

macro_rules! impl_encodable {
  (
    $(
      $typename:ty
    ),*
  ) => {
    $(
      impl Encodable for $typename {
        const ENCODED_SIZE: usize = size_of::<$typename>();

        fn encode<T: Write + ?Sized>(&self, buf: &mut T) -> Result<()> {
          buf.write_all(&self.to_le_bytes())
        }

        unsafe fn decode_fast_safe(pc: &mut *const u8) -> Option<Self> {
          unsafe {
            let v = ptr::read_unaligned(*pc as *const $typename);
            *pc = pc.add(Self::ENCODED_SIZE);
            Some(<$typename>::from_le(v))
          }
        }
      }
    )*
  };
}
impl_encodable! {
  u8,
  u16,
  u32,
  u64,
  u128
}

impl<S, T> Encodable for Packed<T>
where
  T: MixedRadixStructure<BitsType = S>,
  S: Encodable,
{
  const ENCODED_SIZE: usize = S::ENCODED_SIZE;

  fn encode<E: Write + ?Sized>(&self, buf: &mut E) -> Result<()> {
    self.bits().encode(buf)
  }

  unsafe fn decode_fast(pc: &mut *const u8) -> Self {
    unsafe {
      T::try_from_bits(S::decode_fast(pc))
        .map(Packed)
        .unwrap_unchecked()
    }
  }

  unsafe fn decode_fast_safe(pc: &mut *const u8) -> Option<Self> {
    unsafe { T::try_from_bits(S::decode_fast_safe(pc)?).map(Packed) }
  }
}

pub(crate) mod macros {
  #[macro_export]
  macro_rules! impl_on {
    (
      next $name:ident
      $(#[$meta:meta])*
      $visibility:vis set fn $fnname:ident($arg1:ident $(, $param:ident: $paramtype:ty)*) $(-> $out:ty)? {
        $($logic:tt)*
      }
    ) => {
      pastey::paste! {
        const [< _UNUSED_ $fnname:upper _USED >]: () = {
          #[used]
          static _USED: unsafe extern "C" fn($arg1: *mut $name $(, $param: $paramtype)*) $(-> $out)? = $name::[< sart_ $name:lower _ $fnname >];
        };

        #[unsafe(no_mangle)]
        $(#[$meta])*
        $visibility unsafe extern "C" fn [< sart_ $name:lower _ $fnname >]($arg1: *mut Self $(, $param: $paramtype)*) $(-> $out)? {
          $($logic)*
        }

        $(#[$meta])*
        $visibility unsafe fn $fnname(&mut self $(, $param: $paramtype)*) $(-> $out)? {
          let $arg1: *mut Self = self;
          $($logic)*
        }
      }
    };

    (
      next $name:ident
      $(#[$meta:meta])*
      $visibility:vis get fn $fnname:ident($arg1:ident $(, $param:ident: $paramtype:ty)*) $(-> $out:ty)? {
        $($logic:tt)*
      }
    ) => {
      pastey::paste! {
        const [< _UNUSED_ $fnname:upper _USED >]: () = {
          #[used]
          static _USED: unsafe extern "C" fn($arg1: *const $name $(, $param: $paramtype)*) $(-> $out)? = $name::[< sart_ $name:lower _ $fnname >];
        };

        #[unsafe(no_mangle)]
        $(#[$meta])*
        $visibility unsafe extern "C" fn [< sart_ $name:lower _ $fnname >]($arg1: *const Self $(, $param: $paramtype)*) $(-> $out)? {
          $($logic)*
        }

        $(#[$meta])*
        $visibility unsafe fn $fnname(&self $(, $param: $paramtype)*) $(-> $out)? {
          let $arg1: *const Self = self;
          $($logic)*
        }
      }
    };

    (
    $(
      impl $name:ident {
        $(
          $(#[$meta:meta])*
          $visibility:vis $typeof:ident fn $fnname:ident($arg1:ident $(, $param:ident: $paramtype:ty)*) $(-> $out:ty)? {
            $($logic:tt)*
          }
        )*
      }
    )*
    ) => {
      $(
      impl $name {
        $(
          impl_on! {
            next $name
            $(#[$meta])*
            $visibility $typeof fn $fnname($arg1 $(, $param: $paramtype)*) $(-> $out)? {
              $($logic)*
            }
          }
        )*
      }
      )*
    };
  }

  #[macro_export]
  macro_rules! mixedradix_impl {
    (
      $(
        impl $name:ident {
          $($x:tt)*
        }
      ),*
    ) => {
      $(
        impl $name {
          $crate::mixedradix_impl! {
            load $name
            $($x)*
          }
        }
      )*
    };
    (load $name:ident) => {};
    (
      load $name:ident
      $field:ident: boolean {}
      $($x:tt)*
    ) => {
      pastey::paste! {
        const [< _SART_ $name:upper _ $field:upper >]: () = const {
          #[used]
          static [< _SART_ $name:upper _IS_ $field:upper >]: unsafe extern "C" fn(r#this: *const $name) -> bool = $name::[< sart_ $name:lower _is_ $field >];

          #[used]
          static [< _SART_ $name:upper _SET_ $field:upper >]: unsafe extern "C" fn(r#this: *mut $name, val: bool) -> () = $name::[< sart_ $name:lower _set_ $field >];
        };

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn [< sart_ $name:lower _is_ $field >](r#this: *const Self) -> bool {
          unsafe { (*r#this).$field != 0 }
        }

        /// Checks if the field is set
        pub fn [< is_ $field >](&self) -> bool {
          self.$field != 0
        }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn [< sart_ $name:lower _set_ $field >](r#this: *mut Self, val: bool) {
          unsafe { (*r#this).$field = if val { 1 } else { 0 } };
        }

        /// Sets the value of the field
        pub fn [< set_ $field >](&mut self, val: bool) {
          self.$field = if val { 1 } else { 0 };
        }
      }

      $crate::mixedradix_impl! {
        load $name $($x)*
      }
    };
    (
      load $name:ident
      $field:ident: $int:ty { $t:ty }
      $($x:tt)*
    ) => {
      pastey::paste! {
        const [< _SART_ $name:upper _ $field:upper >]: () = const {
          #[used]
          static [< _SART_ $name:upper _GET_ $field:upper >]: unsafe extern "C" fn(r#this: *const $name) -> $t = $name::[< sart_ $name:lower _get_ $field >];

          #[used]
          static [< _SART_ $name:upper _SET_ $field:upper >]: unsafe extern "C" fn(r#this: *mut $name, val: *const $t) -> () = $name::[< sart_ $name:lower _set_ $field >];
        };

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn [< sart_ $name:lower _get_ $field >](r#this: *const Self) -> $t {
          let v = unsafe { (*r#this).$field }.to_le_bytes();

          unsafe { $t::decode_fast(&mut v.as_ptr()) }
        }

        pub fn [< get_ $field >](&self) -> $t {
          let v = self.$field.to_le_bytes();

          unsafe { $t::decode_fast(&mut v.as_ptr()) }
        }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn [< sart_ $name:lower _set_ $field >](r#this: *mut Self, val: *const $t) {
          let mut v = Cursor::new((0usize as $int).to_le_bytes());

          unsafe { (*val).encode(&mut v).unwrap_unchecked() };

          unsafe { (*r#this).$field = $int::from_le_bytes(v.into_inner()) };
        }

        /// Sets the value of the field
        pub fn [< set_ $field >](&mut self, val: &$t) -> () {
          let mut v = Cursor::new((0usize as $int).to_le_bytes());

          unsafe { val.encode(&mut v).unwrap_unchecked() };

          self.$field = $int::from_le_bytes(v.into_inner());
        }
      }

      $crate::mixedradix_impl! {
        load $name $($x)*
      }
    };
  }

  #[macro_export]
  macro_rules! repr_enum {
    (
      $(
        $(#[$meta:meta])*
        $name:ident $container:ty {
          $(
            $(#[$meta2:meta])*
            $variants:ident
          ),*
        }
      )*
    ) => {
      pastey::paste! {
        $(
          #[repr($container)]
          #[derive(Debug, Clone, Copy, PartialEq, Eq)]
          $(#[$meta])*
          pub enum $name {
            $(
              $(#[$meta2])*
              $variants
            ),*
          }

          impl $name {
            pub const TOTAL_VALUES: usize = const {
              $(
                let [< $variants:lower >]: usize = 1;
              )*

              0 $(+ [< $variants:lower >] )*
            };

            pub const MAX_VALUE: usize = const {
              Self::TOTAL_VALUES - 1
            };

            pub const MIN_VALUE: usize = 0;
          }

          const _: () = const {
            let mut acc = 0;

            $(
              assert!($name::$variants as $container as usize == acc, concat!(stringify!($name), "::", stringify!($variants), " is not correctly defined"));
              acc += 1;
            )*

            assert!(acc == $name::TOTAL_VALUES, concat!(stringify!($name), " is not correctly defined"));
          };

          impl Encodable for $name {
            const ENCODED_SIZE: usize = $container::ENCODED_SIZE;

            fn encode<T: Write + ?Sized>(&self, buf: &mut T) -> Result<()> {
              (*self as $container).encode(buf)
            }

            unsafe fn decode_fast_safe(pc: &mut *const u8) -> Option<Self> {
              let val = unsafe { $container::decode_fast(pc) };
              if val as usize > Self::MAX_VALUE {
                return None;
              }

              Some(unsafe { transmute(val) })
            }
          }
        )*
      }
    }
  }

  #[macro_export]
  macro_rules! instruction_decl {
    (
      $(
      $(#[$meta:meta])*
      decl $id:literal $name:ident {
        $(decl {
          $($x:tt)*
        })?

        parse {
          $(
            $(#[$meta2:meta])*
            $component:ident: $t:ty
          ),*
        }
      }
      )*
    ) => {
    pastey::paste! {
      #[repr(u8)]
      pub enum InstructionId {
        $(
          $(#[$meta])*
          $name = $id
        ),*
      }

      #[repr(C)]
      /// cbindgen:export
      pub enum Instruction {
        $(
          $(#[$meta])*
          $name([< $name:upper Instruction >])
        ),*
      }

      impl Instruction {
        pub fn id(&self) -> InstructionId {
          match &self {
            $(
              Self::$name(_) => InstructionId::$name
            ),*
          }
        }
      }

      /// Processes a whole chunk (Instruction Validity is checked)
      pub fn process<T: Read>(r: &mut T) -> Result<Option<Instruction>> {
        let instruction = read_instruction(r)?;

        match instruction {
          $(
            Some(InstructionId::$name) => [< $name:upper Instruction >]::decode(r).map(|x| x.map(Instruction::$name)),
          )*
          _ => Ok(None)
        }
      }
      /// Processes a whole chunk (Instruction Validity is assumed)
      pub unsafe fn process_fast(r: &mut *const u8) -> Instruction {
        match unsafe { read_instruction_fast(r) } {
          $(
            InstructionId::$name => Instruction::$name(unsafe { [< $name:upper Instruction >]::decode_fast(r) }),
          )*
        }
      }
      /// Processes a whole chunk (Instruction Validity is checked)
      pub unsafe fn process_fast_safe(r: &mut *const u8) -> Option<Instruction> {
        let backup = *r;

        let v = unsafe { read_instruction_fast_safe(r) };
        let Some(v) = v else {
          *r = backup;
          return None;
        };
        match v {
          $(
            InstructionId::$name => {
              let e = unsafe { [< $name:upper Instruction >]::decode_fast_safe(r) };
              let Some(e) = e else {
                *r = backup;
                return None;
              };
              Some(Instruction::$name(e))
            },
          )*
        }
      }

      /// Reads the instruction header (InstructionId validity is checked)
      pub fn read_instruction<T: Read>(r: &mut T) -> Result<Option<InstructionId>> {
        let mut id = [0u8; 1];
        r.read_exact(&mut id)?;

        match id[0] {
          $(
            $id => Ok(Some(InstructionId::$name)),
          )*
          _ => Ok(None)
        }
      }
      /// Reads the instruction header (Assumes InstructionId is valid)
      pub unsafe fn read_instruction_fast(r: &mut *const u8) -> InstructionId {
        match unsafe {
          u8::decode_fast(r)
        } {
          $(
            $id => InstructionId::$name,
          )*
          _ => unsafe { unreachable_unchecked() }
        }
      }
      /// Reads the instruction header (InstructionId validity is checked)
      pub unsafe fn read_instruction_fast_safe(r: &mut *const u8) -> Option<InstructionId> {
        match unsafe {
          u8::decode_fast_safe(r)?
        } {
          $(
            $id => Some(InstructionId::$name),
          )*
          _ => None
        }
      }

      /// Parses an instruction (checks if instruction indeed was T)
      pub fn parse<R: Read, T: VMInstruction>(r: &mut R) -> Result<Option<T>> {
        T::decode(r)
      }
      /// Parses an instruction (assumes instruction indeed was T)
      pub unsafe fn parse_fast<T: VMInstruction>(pc: &mut *const u8) -> T {
        unsafe { T::decode_fast(pc) }
      }
      /// Parses an instruction (checks if instruction indeed was T)
      pub unsafe fn parse_fast_safe<T: VMInstruction>(pc: &mut *const u8) -> Option<T> {
        unsafe { T::decode_fast_safe(pc) }
      }

      /// Skips a specific instruction (checks if instruction indeed was T)
      pub fn skip<R: Read, T: VMInstruction>(r: &mut R) -> Result<Option<()>> {
        T::decode(r).map(|x| x.map(|_| ()))
      }
      /// Skips a specific instruction (assumes the instruction was T)
      pub unsafe fn skip_fast<T: VMInstruction>(pc: &mut *const u8) -> () {
        unsafe { *pc = pc.add(T::ENCODED_SIZE) };
      }
      /// Skips a specific instruction (checks if instruction indeed was T)
      pub unsafe fn skip_fast_safe<T: VMInstruction>(pc: &mut *const u8) -> Option<()> {
        unsafe { T::decode_fast_safe(pc)? };
        Some(())
      }

      /// Skips an instruction
      pub fn skip_instruction<R: Read>(r: &mut R) -> Result<Option<InstructionId>> {
        process(r).map(|x| x.map(|t| t.id()))
      }
      /// Skips an instruction (assumes the stream has valid instructions)
      pub unsafe fn skip_instruction_fast(pc: &mut *const u8) -> InstructionId {
        unsafe { process_fast(pc).id() }
      }
      /// Skips an instruction
      pub unsafe fn skip_instruction_fast_safe(pc: &mut *const u8) -> Option<InstructionId> {
        unsafe { process_fast_safe(pc).map(|x| x.id()) }
      }

      /// C Binding Functions based on `_fast` variants
      pub mod cbind {
        use super::*;

        const _: () = {
          #[used]
          static _SART_SKIP: unsafe extern "C" fn(pc: *mut *const u8) -> InstructionId = sart_skip_instruction;

          #[used]
          static _SART_READ: unsafe extern "C" fn(pc: *mut *const u8) -> InstructionId = sart_read_instruction;

          #[used]
          static _SART_PROCESS: unsafe extern "C" fn(pc: *mut *const u8) -> Instruction = sart_process_instruction;

          $(
            #[used]
            static [< _SART_KEEP_SKIP_FAST_ $name:upper>]: unsafe extern "C" fn(pc: *mut *const u8) -> () = [< sart_skip_fast_ $name:lower _instruction >];

            #[used]
            static [< _SART_KEEP_PARSE_FAST_ $name:upper>]: unsafe extern "C" fn(pc: *mut *const u8) -> [< $name:upper Instruction >] = [< sart_parse_fast_ $name:lower _instruction >];
          )*
        };

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn sart_skip_instruction(pc: *mut *const u8) -> InstructionId {
          unsafe { skip_instruction_fast(&mut *pc) }
        }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn sart_read_instruction(pc: *mut *const u8) -> InstructionId {
          unsafe { read_instruction_fast(&mut *pc) }
        }

        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn sart_process_instruction(pc: *mut *const u8) -> Instruction {
          unsafe { process_fast(&mut *pc) }
        }

        $(
          #[unsafe(no_mangle)]
          pub unsafe extern "C" fn [< sart_skip_fast_ $name:lower _instruction >](pc: *mut *const u8) -> () {
            unsafe { skip_fast::<[< $name:upper Instruction >]>(&mut *pc) }
          }

          #[unsafe(no_mangle)]
          pub unsafe extern "C" fn [< sart_parse_fast_ $name:lower _instruction >](pc: *mut *const u8) -> [< $name:upper Instruction >] {
            unsafe { parse_fast(&mut *pc) }
          }
        )*
      }

    $(
      pub const [< OP_INSTRUCTION_ $name:upper >]: u8 = $id;

      $(
        pub mod [< $name:lower >] {
          use crate::*;
          use crate::ctr::prelude::*;
          $($x)*
        }
      )?

      $(#[$meta])*
      #[repr(C)]
      /// cbindgen:export
      pub struct [< $name:upper Instruction >] {
        $(
          $(#[$meta2])*
          pub $component: $t
        ),*
      }

      impl [< $name:upper Instruction >] {
        $(
          pub fn [< get_ $component >](&self) -> $t {
            self.$component
          }
        )*
      }

      impl Encodable for [< $name:upper Instruction >] {
        const ENCODED_SIZE: usize = 0 $(+ <$t as Encodable>::ENCODED_SIZE)*;

        fn encode<T: Write + ?Sized>(&self, buf: &mut T) -> Result<()> {
          $(
            <$t as Encodable>::encode(&self.$component, buf)?;
          )*

          Ok(())
        }

        #[allow(unused_assignments)]
        unsafe fn decode_fast(pc: &mut *const u8) -> Self {
          unsafe {
            $(
              let $component = <$t as Encodable>::decode_fast(pc);
            )*

            Self {
              $($component),*
            }
          }
        }


        #[allow(unused_assignments)]
        unsafe fn decode_fast_safe(pc: &mut *const u8) -> Option<Self> {
          unsafe {
            let snapshot = *pc;
            $(
              let Some($component) = <$t as Encodable>::decode_fast_safe(pc) else {
                *pc = snapshot;
                return None;
              };
            )*

            Some(Self {
              $($component),*
            })
          }
        }
      }

      impl VMInstruction for [< $name:upper Instruction >] {}

    )*}
    };
  }
}
