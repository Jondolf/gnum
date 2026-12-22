use crate::{
    num::{Int, Signed},
    simd::SimdLike,
};
use core::simd::{Mask, MaskElement, Simd, SimdElement};

impl<T: SimdElement + SimdLike<Element = T, Mask = bool>, const N: usize> SimdLike for Simd<T, N>
where
    Simd<<T as SimdElement>::Mask, N>: Int + Signed,
{
    const LANES: usize = N;
    type Element = T;
    type Mask = Mask<<T as SimdElement>::Mask, N>;
    type Index = <Simd<<T as SimdElement>::Mask, N> as Int>::Unsigned;
    type Array = [T; N];

    #[inline]
    fn splat(val: Self::Element) -> Self {
        Self::splat(val)
    }

    #[inline]
    fn to_array(self) -> Self::Array {
        Self::to_array(self)
    }

    #[inline]
    fn extract(&self, i: usize) -> Self::Element {
        self[i]
    }

    #[inline]
    unsafe fn extract_unchecked(&self, i: usize) -> Self::Element {
        unsafe { *self.as_array().get_unchecked(i) }
    }

    #[inline]
    fn replace(&mut self, i: usize, value: Self::Element) {
        self[i] = value;
    }

    #[inline]
    unsafe fn replace_unchecked(&mut self, i: usize, value: Self::Element) {
        unsafe { *self.as_mut_array().get_unchecked_mut(i) = value }
    }
}

impl<T: MaskElement + SimdLike<Element = T, Mask = bool>, const N: usize> SimdLike for Mask<T, N>
where
    Simd<T, N>: Int + Signed,
{
    const LANES: usize = N;
    type Element = bool;
    type Mask = Self;
    type Index = <Simd<T, N> as Int>::Unsigned;
    type Array = [bool; N];

    #[inline]
    fn splat(value: Self::Element) -> Self {
        Self::splat(value)
    }

    #[inline]
    fn to_array(self) -> Self::Array {
        Self::to_array(self)
    }

    #[inline]
    fn extract(&self, i: usize) -> Self::Element {
        self.test(i)
    }

    #[inline]
    unsafe fn extract_unchecked(&self, i: usize) -> Self::Element {
        unsafe { self.test_unchecked(i) }
    }

    #[inline]
    fn replace(&mut self, i: usize, value: Self::Element) {
        self.set(i, value);
    }

    #[inline]
    unsafe fn replace_unchecked(&mut self, i: usize, value: Self::Element) {
        unsafe { self.set_unchecked(i, value) }
    }
}
