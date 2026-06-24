// Structs are either sized and aligned or SoA
//
// Aligned access needs a jump table of native instructions. SoA bypasses this.
//
// SoA could be challenging to nest structs without blowing up size of outer structs.
//
// Aligned AoS would probably be necessary for FFI, maybe as an option
//

use std::collections::HashMap;

use fearless_simd::Simd;

pub enum Col {
	U8(Vec<u8>),
	U16(Vec<u16>),
	U32(Vec<u32>),
	U64(Vec<u64>),
	U128(Vec<u128>),

	I8(Vec<i8>),
	I16(Vec<i16>),
	I32(Vec<i32>),
	I64(Vec<i64>),
	I128(Vec<i128>),

	F32(Vec<f32>),
	F64(Vec<f64>),
}

impl Col {
	pub fn len(&self) -> usize {
		match self {
			Col::B8(v) => v.len(),
			Col::B16(v) => v.len(),
			Col::B32(v) => v.len(),
			Col::B64(v) => v.len(),
			Col::B128(v) => v.len(),
			Col::B256(v) => v.len(),
			Col::B512(v) => v.len(),
		}
	}
}

pub struct SoA {
	fields: HashMap<String, Col>,
}
