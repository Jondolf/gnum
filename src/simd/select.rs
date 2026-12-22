use super::MaskLike;

/// Choose elements from two vectors using a mask.
///
/// For each element in the mask, choose the corresponding element from `true_values` if
/// that element mask is true, and `false_values` if that element mask is false.
pub trait Select<T>: MaskLike {
    /// Choose elements from two vectors.
    ///
    /// For each element in the mask, choose the corresponding element from `true_values` if
    /// that element mask is true, and `false_values` if that element mask is false.
    fn select(self, true_values: T, false_values: T) -> T;
}

macro_rules! impl_select_scalar {
    ($($t:ty),*) => {
        $(
            impl Select<$t> for bool {
                #[inline(always)]
                fn select(self, true_values: $t, false_values: $t) -> $t {
                    core::hint::select_unpredictable(self, true_values, false_values)
                }
            }
        )*
    };
}

impl_select_scalar!(u8, u16, u32, u64, usize);
impl_select_scalar!(i8, i16, i32, i64, isize);
impl_select_scalar!(f32, f64);
impl_select_scalar!(bool);
