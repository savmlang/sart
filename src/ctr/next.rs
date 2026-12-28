use std::ops::{Deref, DerefMut};

use crate::{ctr::Packed64, structures::QuadPackedData};

pub type VMThread = Aligned<RawVMThread>;

#[repr(C)]
#[derive(Clone, Copy)]
/// Each SaVM Thread has a SINGLE instance of VMThread
pub struct RawVMThread {
  // --- Hot Path Flags (0-7) ---
  pub flags: u32,
  pub opcode: u32,

  pub payload: Packed64,
}

pub mod flags {
  pub const FLAG_VM_OSR: u32 = 1 << 0;
}

pub mod opcodes {
  pub const OPCODE_EXIT_OK: u32 = 0;
}

#[repr(C, align(64))]
pub struct Aligned<T>(pub T);

impl<T> Deref for Aligned<T> {
  type Target = T;
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}
impl<T> DerefMut for Aligned<T> {
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.0
  }
}

pub type VMCompactTaskState = Aligned<RawVMTaskState>;
pub type CVMCompactTaskState = RawVMTaskState;

/// The Compacted VM Task State
///
/// 1. [`*mut VMTaskState`] as [`*mut VMCompactTaskState`] is fully valid
/// 2. [`*const VMTaskState`] as [`*const VMCompactTaskState`] is fully valid
///
/// This structure cannot be constructed on its own
#[repr(C)]
pub struct RawVMTaskState {
  pub r1: QuadPackedData,
  pub r2: QuadPackedData,
  pub r3: QuadPackedData,
  pub r4: QuadPackedData,
  pub r5: QuadPackedData,
  pub r6: QuadPackedData,
  pub r7: QuadPackedData,
  pub r8: QuadPackedData,

  // -- Rest of the VM Task State --
  pub r9: QuadPackedData,
  pub r10: QuadPackedData,
  pub r11: QuadPackedData,
  pub r12: QuadPackedData,
  pub r13: QuadPackedData,
  pub r14: QuadPackedData,
  pub r15: QuadPackedData,
  pub r16: QuadPackedData,

  pub r17: QuadPackedData,
  pub r18: QuadPackedData,
  pub r19: QuadPackedData,
  pub r20: QuadPackedData,
  pub r21: QuadPackedData,
  pub r22: QuadPackedData,
  pub r23: QuadPackedData,
  pub r24: QuadPackedData,

  pub r25: QuadPackedData,
  pub r26: QuadPackedData,
  pub r27: QuadPackedData,
  pub r28: QuadPackedData,
  pub r29: QuadPackedData,
  pub r30: QuadPackedData,
  pub r31: QuadPackedData,
  pub r32: QuadPackedData,

  _internal: (),
}

#[unsafe(export_name = "_sart_echo_vmtaskstate")]
/// Literally ECHOes a structure
pub unsafe extern "C" fn echo(s: RawVMTaskState) -> RawVMTaskState {
  s
}

#[repr(align(64))]
/// The whole unexpanded VM Task State
///
/// This structure is used by the interpreter
pub struct VMTaskState(pub RawVMTaskState);

impl VMTaskState {
  pub fn compact_ref<'a>(&'a self) -> &'a VMCompactTaskState {
    unsafe { &*(self as *const _ as *const VMCompactTaskState) }
  }

  pub fn compact_mut<'a>(&'a mut self) -> &'a mut VMCompactTaskState {
    unsafe { &mut *(self as *mut _ as *mut VMCompactTaskState) }
  }
}
