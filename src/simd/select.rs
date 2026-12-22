use super::MaskLike;

/// Choose elements from two values using a mask.
///
/// For each element in the mask, choose the corresponding element from `true_values` if
/// that element mask is true, and `false_values` if that element mask is false.
///
/// Selection is usually performed with method call syntax using [`MaskLike::select`],
/// as in `mask.select(true_values, false_values)`.
///
/// # Example
///
/// ```
/// use gnum::simd::{MaskLike, Select, SimdLike};
///
/// #[derive(Clone, Copy, Debug, PartialEq)]
/// struct Vec2<T> {
///     x: T,
///     y: T,
/// }
///
/// impl<T: SimdLike> Select<T::Mask> for Vec2<T> {
///     fn select(mask: T::Mask, true_values: Self, false_values: Self) -> Self {
///         Vec2 {
///             x: mask.select(true_values.x, false_values.x),
///             y: mask.select(true_values.y, false_values.y),
///         }
///     }
/// }
///
/// let a = Vec2 { x: 1.0_f32, y: 2.0 };
/// let b = Vec2 { x: 3.0_f32, y: 4.0 };
/// assert_eq!(true.select(a, b), a);
/// assert_eq!(false.select(a, b), b);
/// ```
pub trait Select<M: MaskLike>: Sized {
    /// Choose elements from two values using a mask.
    ///
    /// For each element in the mask, choose the corresponding element from `true_values` if
    /// that element mask is true, and `false_values` if that element mask is false.
    #[must_use = "method returns a new value and does not mutate the original inputs"]
    fn select(mask: M, true_values: Self, false_values: Self) -> Self;
}

macro_rules! impl_select_scalar {
    ($($t:ty),*) => {
        $(
            impl Select<bool> for $t {
                #[inline(always)]
                fn select(mask: bool, true_values: $t, false_values: $t) -> $t {
                    core::hint::select_unpredictable(mask, true_values, false_values)
                }
            }
        )*
    };
}

impl_select_scalar!(u8, u16, u32, u64, usize);
impl_select_scalar!(i8, i16, i32, i64, isize);
impl_select_scalar!(f32, f64);
impl_select_scalar!(bool);
