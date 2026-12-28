use super::prelude::*;
use crate::{
  ctr::next::RawVMTaskState, impl_on, instruction_decl, mixedradix_impl, repr_enum,
  structures::QuadPackedData,
};

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocPtrProperties {
  pub nonnull: bool,
  pub readonly: bool,
  pub noalias: bool,
}

repr_enum! {
  RegSrc u8 {
    R1,
    R2,
    R3,
    R4,
    R5,
    R6,
    R7,
    R8,
    R9,
    R10,
    R11,
    R12,
    R13,
    R14,
    R15,
    R16,
    R17,
    R18,
    R19,
    R20,
    R21,
    R22,
    R23,
    R24,
    R25,
    R26,
    R27,
    R28,
    R29,
    R30,
    R31,
    R32
  }

  Alignment u8 {
    B1,
    B2,
    B4,
    B8,
    B16,
    B32,
    B64
  }

  #[allow(non_camel_case_types)]
  TypeWidth u8 {
    /// w64 = 64bits
    w64,
    /// w32 = 32bits
    w32,
    /// w16 = 16bits
    w16,
    /// w8 = 8bits
    w8
  }

  #[allow(non_camel_case_types)]
  NumberTypeData u8 {
    /// u64 = 64bits
    u64,
    /// u32 = 32bits
    u32,
    /// u16 = 16bits
    u16,
    /// u8 = 8bits
    u8,

    /// i64 = 64bits
    i64,
    /// i32 = 32bits
    i32,
    /// i16 = 16bits
    i16,
    /// i8 = 8bits
    i8,

    /// f64 = 64bits
    f64,

    /// f32 = 32bits
    f32
  }

  #[allow(non_camel_case_types)]
  IntTypeData u8 {
    /// u64 = 64bits
    u64,
    /// u32 = 32bits
    u32,
    /// u16 = 16bits
    u16,
    /// u8 = 8bits
    u8,

    /// i64 = 64bits
    i64,
    /// i32 = 32bits
    i32,
    /// i16 = 16bits
    i16,
    /// i8 = 8bits
    i8
  }

  #[allow(non_camel_case_types)]
  FloatTypeData u8 {
    /// f64 = 64bits
    f64,
    /// f32 = 32bits
    f32
  }
}

mixedradix! {
  #[derive(Debug, Clone, Copy)]
  #[repr(C)]
  #[bits(16)]
  /// cbindgen:export
  pub struct LocSrc {
    /// Location kind [super::LocKind]
    pub ptr: 2,

    /// The pointer is explicitly NOT null
    pub nonnull: 2,
    /// The pointer is explicitly READONLY
    pub readonly: 2,
    /// The pointer is volatile
    pub volatile: 2,

    /// Alias Analysis Proposal
    ///
    /// This one will be defined
    pub noalias: 2,

    pub align: 7,

    /// A [RegSrc]
    pub src: 32,
  }
}
mixedradix_impl! {
  impl LocSrc {
    ptr: boolean {}
    src: u8 { RegSrc }
  }
}
impl_on! {
  impl LocSrc {
    /// Resolves the LocSrc with respect to a taskstate
    pub get fn get(this, ts: *mut RawVMTaskState) -> *mut QuadPackedData {
      let s = unsafe { (ts as *mut QuadPackedData).add((*this).src as usize) };
      if unsafe { (*this).is_ptr() } {
        return unsafe { (*s).selfref };
      }

      s
    }
  }

  impl RegSrc {
    /// Dereferences the RegSrc to get the QuadPackedData required.
    pub get fn get_asvalue(this, p: *mut RawVMTaskState) -> QuadPackedData {
      unsafe { *(p as *mut QuadPackedData).add((*this) as u8 as _) }
    }

    /// Dereferences the RegSrc and treats the value as a pointer
    pub get fn get_ptr_from(this, p: *mut RawVMTaskState) -> *mut QuadPackedData {
      unsafe { (*(p as *mut QuadPackedData).add((*this) as u8 as _)).selfref }
    }

    /// Gets the pointer of the register source
    pub get fn get_ptr_to(this, p: *mut RawVMTaskState) -> *mut QuadPackedData {
      unsafe { (p as *mut QuadPackedData).add((*this) as u8 as _) }
    }
  }
}

instruction_decl! {
  /// This instruction can only be called
  /// at the beginning of a SaVM Section
  ///
  /// ```c
  /// stackalloc
  /// stackalloc
  /// ... # Whatever section instruction id
  /// ```
  ///
  /// # Stack Alloc
  ///
  /// Requests an allocation of a stack (also
  /// called a stack slot)
  ///
  /// And places the pointer to the stack slot
  /// in the provided `reg`
  decl 0 StackAlloc {
    parse {
      /// The `reg` to write the new stack pointer
      /// to
      dst: RegSrc,
      /// Power of Two Alignment
      ///
      /// Please note:
      /// - align_pow == 0 is alignment=1
      /// - align_pow is then computed to 2^align_pow
      ///   as u64
      align_pow: u8,
      /// Size of the requested stack slot
      size: u32
    }
  }

  /// # Mark
  ///
  /// This is a virtual instruction
  ///
  /// A mark instruction marks this
  /// point with a `marker`.
  ///
  /// This is synonymous with a scope
  /// ```c
  /// void main() {
  ///   label1: # This is a marker
  ///     ....
  ///   jmp label1
  /// }
  /// ```
  ///
  /// Unlike in **C** a SaVM marker
  /// is a **64 bit immediate**
  ///
  /// ## Secondary Usage
  ///
  /// ```rust
  /// if (marker & 1 << 63) > 0 {
  ///   // Opts this marker out of JIT OSR
  /// }
  /// ```
  decl 1 Mark {
    parse {
      /// The marker label
      marker: u64
    }
  }

  /// # Mov
  ///
  /// Copies the 8byte immediate from `src` and
  /// writes to `dst`
  decl 2 Mov {
    parse {
      /// The source register to copy from
      src: RegSrc,
      /// The destination register to copy to
      dst: RegSrc
    }
  }

  /// # VCopy
  ///
  /// VCopy stands for **vectored copy**
  ///
  /// In SaVM, the vectored copy copies from
  /// the pointer stored in src to the pointer
  /// stored in dst
  ///
  /// count is stored from another register
  decl 3 VCopy {
    decl {
      mixedradix! {
        #[bits(8)]
        #[derive(Debug, Clone, Copy)]
        #[repr(C)]
        /// cbindgen:export
        pub struct VCopyArgs {
          /// # NonOverlapping
          ///
          /// The source and destination
          /// will not overlap (memcpy).
          ///
          /// Default: `0` (memmove)
          pub nonoverlapping: 2,
        }
      }

      mixedradix_impl! {
        impl VCopyArgs {
          nonoverlapping: boolean {}
        }
      }
    }
    parse {
      /// The pointer (source) to copy from
      ///
      /// Please note that LocSrc.ptr == 0 is undefined
      src_ptr: Packed<LocSrc>,
      /// The pointer (destination) to copy to
      ///
      /// Please note that LocSrc.ptr == 0 is undefined
      dst_ptr: Packed<LocSrc>,
      /// The count as set in register (u32)
      count_reg: RegSrc,
      /// Vectored Copy Arguments
      args: Packed<vcopy::VCopyArgs>
    }
  }

  /// # Reg
  ///
  /// Loads an immediate 8bytes in a register
  decl 4 Reg {
    parse {
      dst: RegSrc,
      imm: u64
    }
  }

  /// # Jmp
  ///
  /// Unconditional jump to the specified marker
  decl 5 Jmp {
    parse {
      /// The marker to jump to
      marker: u64
    }
  }

  /// # JIf
  ///
  /// Jumps if the specified condition is satisfied
  decl 6 JIf {
    decl {
      mixedradix! {
        #[bits(8)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[repr(C)]
        /// cbindgen:export
        pub struct JIfArgs {
          /// `notzero` is defined as:
          /// - `true`: Jump Not Zero
          /// - `false`: Jump If Zero
          pub notzero: 2,
          /// See [super::TypeWidth]
          pub width: 4
        }
      }

      mixedradix_impl! {
        impl JIfArgs {
          notzero: boolean {}
          width: u8 { super::TypeWidth }
        }
      }
    }
    parse {
      /// The `src` to read through
      src: Packed<LocSrc>,
      /// JIf Arguments
      args: Packed<jif::JIfArgs>,
      /// The marker to jump to
      marker: u64
    }
  }
}
