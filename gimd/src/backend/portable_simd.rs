use gnum::{
    num::{Int, Signed},
    simd::{MaskCast, Select, SimdLike},
};

use super::{RealElement, SimdElement, sealed::Sealed};
use core::simd::{Mask, Simd, SimdElement as CoreSimdElement};

impl<T: CoreSimdElement, const N: usize> Sealed<N> for T {}

macro_rules! simd_element {
    ($($element:ty => $mask:ty, $index:ty);* $(;)?) => {
        $(
            impl<const N: usize> SimdElement<N> for $element
            where
                Simd<$element, N>: SimdLike<Element = $element, Mask = Mask<$mask, N>, Array = [$element; N]>,
                Simd<$mask, N>: Int + Signed,
                Mask<$mask, N>: core::fmt::Debug
                    + MaskCast<Int = Simd<$mask, N>>
                    + Select<Simd<$element, N>>
                    + Select<Mask<$mask, N>>,
            {
                type Vector = Simd<$element, N>;
                type VectorMask = Mask<$mask, N>;
                type VectorMaskInt = Simd<$mask, N>;
                type IndexElement = $index;

                #[inline]
                fn vector_as_array(vector: &Self::Vector) -> &[Self; N] {
                    vector.as_array()
                }

                #[inline]
                fn vector_as_mut_array(vector: &mut Self::Vector) -> &mut [Self; N] {
                    vector.as_mut_array()
                }

                #[inline]
                fn mask_from_array(array: [bool; N]) -> Self::VectorMask {
                    Mask::from_array(array)
                }

                #[inline]
                fn mask_to_array(mask: Self::VectorMask) -> [bool; N] {
                    mask.to_array()
                }
            }
        )*
    };
}

simd_element! {
    f32 => i32, u32; f64 => i64, u64;
    i8 => i8, u8; i16 => i16, u16; i32 => i32, u32; i64 => i64, u64; isize => isize, usize;
    u8 => i8, u8; u16 => i16, u16; u32 => i32, u32; u64 => i64, u64; usize => isize, usize;
}

impl<const N: usize> RealElement<N> for f32
where
    f32: SimdElement<N>,
    i32: SimdElement<N>,
{
    type I32Element = i32;
}

impl<const N: usize> RealElement<N> for f64
where
    f64: SimdElement<N>,
    i32: SimdElement<N>,
{
    type I32Element = i32;
}
