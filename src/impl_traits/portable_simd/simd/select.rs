use crate::simd::Select;
use core::simd::{Mask, MaskElement, Simd, SimdElement};

impl<T: SimdElement, const N: usize> Select<Mask<T::Mask, N>> for Simd<T, N> {
    #[inline]
    fn select(mask: Mask<T::Mask, N>, true_values: Self, false_values: Self) -> Self {
        core::simd::Select::select(mask, true_values, false_values)
    }
}

impl<T: MaskElement, const N: usize> Select<Mask<T::Mask, N>> for Mask<T, N> {
    #[inline]
    fn select(mask: Mask<T::Mask, N>, true_values: Self, false_values: Self) -> Self {
        core::simd::Select::select(mask, true_values, false_values)
    }
}
