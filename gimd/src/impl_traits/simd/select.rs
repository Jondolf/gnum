use crate::{Mask, Simd, SimdElement};
use gnum::simd::Select;

impl<T: SimdElement<N>, const N: usize> Select<Mask<T, N>> for Simd<T, N> {
    #[inline]
    fn select(mask: Mask<T, N>, true_values: Self, false_values: Self) -> Self {
        Simd::from_inner(Select::select(mask.0, true_values.0, false_values.0))
    }
}

impl<T: SimdElement<N>, const N: usize> Select<Mask<T, N>> for Mask<T, N> {
    #[inline]
    fn select(mask: Mask<T, N>, true_values: Self, false_values: Self) -> Self {
        Mask::from_inner(Select::select(mask.0, true_values.0, false_values.0))
    }
}
