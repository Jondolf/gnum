use crate::{
    cmp::NumEq,
    num::{Num, NumCast, One, Zero},
    simd::{MaskCast, MaskLike, SimdLike},
};

/// Choose one of several values for each element of a vector using an index.
///
/// For each lane, this chooses the corresponding lane of `values[i]`,
/// where `i` is the corresponding lane of `index`.
pub trait SelectIndex: SimdLike {
    /// Choose one of several values for each element of a vector using an index.
    ///
    /// For each lane, this chooses the corresponding lane of `values[i]`,
    /// where `i` is the corresponding lane of `index`.
    ///
    /// If an index is outside `0..N`, this chooses the corresponding lane of `fallback`.
    /// If `values` is empty, `fallback` is returned.
    ///
    /// This is equivalent to a chain of [`MaskLike::select`] calls.
    ///
    /// # Panics
    ///
    /// Panics if `N` exceeds the number of values representable by
    /// [`Self::Index`](SimdLike::Index).
    ///
    /// # Example
    ///
    /// ```
    /// use gnum::simd::SelectIndex;
    ///
    /// assert_eq!(f32::select_index_or(1, [10.0, 20.0, 30.0], -1.0), 20.0);
    /// assert_eq!(i32::select_index_or(3, [10, 20, 30], -1), -1);
    /// ```
    #[must_use = "method returns a new value and does not mutate the original value"]
    fn select_index_or<const N: usize>(
        index: Self::Index,
        values: [Self; N],
        fallback: Self,
    ) -> Self
    where
        Self: Copy;
}

impl<T: SimdLike> SelectIndex for T
where
    <T::Index as SimdLike>::Mask: MaskCast<Int = <T::Mask as MaskCast>::Int>,
    <T::Index as SimdLike>::Element: NumCast<usize>,
{
    #[inline]
    fn select_index_or<const N: usize>(
        index: Self::Index,
        values: [Self; N],
        fallback: Self,
    ) -> Self
    where
        Self: Copy,
    {
        let Some((&last, elements)) = values.split_last() else {
            return fallback;
        };

        let largest_index: usize = Self::Index::MAX.extract(0).cast();
        assert!(
            elements.len() <= largest_index,
            "`select_index_or` has more values than its index type can represent"
        );

        let mut result = fallback;
        let mut value_index = Self::Index::ZERO;
        for &value in elements {
            result = index
                .num_eq(value_index)
                .cast::<Self::Mask>()
                .select(value, result);
            value_index += Self::Index::ONE;
        }

        index
            .num_eq(value_index)
            .cast::<Self::Mask>()
            .select(last, result)
    }
}
