//! Traits for abstracting [SIMD] operations over both scalar and SIMD types.
//!
//! [SIMD]: https://en.wikipedia.org/wiki/Single_instruction,_multiple_data

mod mask_cast;
mod mask_like;
mod option_like;
mod reduce;
mod select;
mod select_index;
mod shuffle;
mod simd_like;
mod simd_option;
mod swizzle;
mod transpose;

pub use mask_cast::MaskCast;
pub use mask_like::MaskLike;
pub use option_like::OptionLike;
#[cfg(any(feature = "portable_simd", feature = "wide"))]
pub(crate) use reduce::generic_reduce_stable;
pub use reduce::{Reduce, ReduceBitwise};
pub use select::Select;
pub use select_index::SelectIndex;
pub use shuffle::{Shuffle4, Shuffle8};
pub use simd_like::SimdLike;
pub use simd_option::SimdOption;
pub use swizzle::Swizzle;
pub use transpose::{Transpose, TransposeRows};
#[cfg(any(feature = "portable_simd", feature = "wide"))]
pub(crate) use transpose::{blocked_transpose, generic_transpose};
