use super::{MaskLike, Select};

/// Base trait for option-like types used in conditional logic.
///
/// This trait is implemented by [`Option`] as well as [`SimdOption`] for SIMD mask types.
/// It is designed to abstract the behavior of [`Option`] to enable the use of optional values
/// in an [AoSoA] setting.
///
/// # Eager Evaluation
///
/// Unlike [`Option`], a [`SimdOption`] can be `Some` in some lanes and `None` in others.
/// Because of this, closures passed to methods like [`map`](OptionLike::map) and
/// [`and_then`](OptionLike::and_then) may be called even if every lane is `None`,
/// and may be called with the unspecified contents of `None` lanes.
///
/// Generic code should not rely on closures being called lazily,
/// or on them only observing `Some` values.
///
/// # Example
///
/// ```
/// use gnum::num::Real;
/// use gnum::simd::{MaskLike, OptionLike, SimdLike};
///
/// fn try_recip<T: Real>(x: T) -> <T::Mask as MaskLike>::Option<T> {
///     OptionLike::new(x.recip(), x.num_ne(T::ZERO))
/// }
///
/// assert_eq!(try_recip(2.0_f32), Some(0.5));
/// assert_eq!(try_recip(0.0_f32), None);
/// ```
///
/// [`SimdOption`]: crate::simd::SimdOption
/// [`SimdOption<T, T::Mask>`]: crate::simd::SimdOption
/// [SimdLike]: crate::simd::SimdLike
/// [AoSoA]: https://en.wikipedia.org/wiki/AoS_and_SoA
pub trait OptionLike<T>: Sized {
    /// The mask type indicating which lanes of this option are `Some`.
    type Mask: MaskLike<Option<T> = Self>;

    /// Creates a new option from a value and a mask.
    ///
    /// Each lane is `Some` if the corresponding lane of `mask` is `true`, and `None` otherwise.
    #[must_use = "method returns a new option and does not mutate the original value"]
    fn new(value: T, mask: Self::Mask) -> Self;

    /// Creates a new option where every lane is `Some`.
    #[must_use = "method returns a new option and does not mutate the original value"]
    fn some(value: T) -> Self;

    /// Creates a new option where every lane is `None`.
    ///
    /// For [`SimdOption`], the contents of the option are set to [`T::default()`](Default::default).
    /// To create an option where every lane is `None` for a type that does not implement [`Default`],
    /// use [`OptionLike::new`] with [`MaskLike::FALSE`].
    ///
    /// [`SimdOption`]: crate::simd::SimdOption
    #[must_use = "method returns a new option and does not mutate the original value"]
    fn none() -> Self
    where
        T: Default;

    /// Returns a mask that is `true` for each lane that is `Some`.
    #[must_use = "if you intended to assert that this has a value, consider `.unwrap()` instead"]
    fn is_some(&self) -> Self::Mask;

    /// Returns a mask that is `true` for each lane that is `Some`
    /// and whose value matches a predicate.
    #[must_use = "method returns a new mask and does not mutate the original value"]
    fn is_some_and(self, f: impl FnOnce(T) -> Self::Mask) -> Self::Mask;

    /// Returns a mask that is `true` for each lane that is `None`.
    #[must_use = "if you intended to assert that this doesn't have a value, consider wrapping this in an `assert!()` instead"]
    fn is_none(&self) -> Self::Mask;

    /// Returns a mask that is `true` for each lane that is `None`
    /// or whose value matches a predicate.
    #[must_use = "method returns a new mask and does not mutate the original value"]
    fn is_none_or(self, f: impl FnOnce(T) -> Self::Mask) -> Self::Mask;

    /// Returns the contained `Some` value, consuming the `self` value.
    ///
    /// # Panics
    ///
    /// Panics if any lane is `None` with a custom panic message provided by `msg`.
    #[track_caller]
    fn expect(self, msg: &str) -> T;

    /// Returns the contained `Some` value, consuming the `self` value.
    ///
    /// # Panics
    ///
    /// Panics if any lane is `None`.
    #[track_caller]
    fn unwrap(self) -> T;

    /// Returns the contained `Some` value or a provided default.
    ///
    /// For each lane, this chooses the contained value if the lane is `Some`,
    /// and the corresponding lane of `default` if the lane is `None`.
    fn unwrap_or(self, default: T) -> T
    where
        Self::Mask: Select<T>;

    /// Returns the contained `Some` value or computes it from a closure.
    ///
    /// Note that `f` may be called even if every lane is `Some`.
    fn unwrap_or_else(self, f: impl FnOnce() -> T) -> T
    where
        Self::Mask: Select<T>;

    /// Returns the contained `Some` value or a default.
    ///
    /// For each lane, this chooses the contained value if the lane is `Some`,
    /// and the corresponding lane of [`T::default()`](Default::default) if the lane is `None`.
    fn unwrap_or_default(self) -> T
    where
        T: Default,
        Self::Mask: Select<T>;

    /// Maps an option of `T` to an option of `U` by applying a function to a contained value,
    /// preserving the `None` lanes.
    ///
    /// Note that `f` may be called even if every lane is `None`.
    fn map<U>(self, f: impl FnOnce(T) -> U) -> <Self::Mask as MaskLike>::Option<U>;

    /// Returns the provided default result for `None` lanes,
    /// or applies a function to the contained value for `Some` lanes.
    ///
    /// Note that `f` may be called even if every lane is `None`.
    fn map_or<U>(self, default: U, f: impl FnOnce(T) -> U) -> U
    where
        Self::Mask: Select<U>;

    /// Computes a default function result for `None` lanes,
    /// or applies a different function to the contained value for `Some` lanes.
    ///
    /// Note that both `default` and `f` may be called regardless of which lanes are `Some`.
    fn map_or_else<U>(self, default: impl FnOnce() -> U, f: impl FnOnce(T) -> U) -> U
    where
        Self::Mask: Select<U>;

    /// Returns `None` for lanes where `self` is `None`, and `optb` otherwise.
    fn and<U>(
        self,
        optb: <Self::Mask as MaskLike>::Option<U>,
    ) -> <Self::Mask as MaskLike>::Option<U>;

    /// Returns `None` for lanes where `self` is `None`, and otherwise calls `f`
    /// with the wrapped value and returns the result.
    ///
    /// Some languages call this operation flatmap.
    ///
    /// Note that `f` may be called even if every lane is `None`.
    fn and_then<U>(
        self,
        f: impl FnOnce(T) -> <Self::Mask as MaskLike>::Option<U>,
    ) -> <Self::Mask as MaskLike>::Option<U>;

    /// Returns `None` for lanes where `self` is `None`, and otherwise calls `predicate`
    /// with the wrapped value. Each lane is `Some` if `predicate` returns `true` for that lane,
    /// and `None` otherwise.
    ///
    /// Note that `predicate` may be called even if every lane is `None`.
    fn filter(self, predicate: impl FnOnce(&T) -> Self::Mask) -> Self;

    /// Returns `self` for lanes where it contains a value, and `optb` otherwise.
    fn or(self, optb: Self) -> Self
    where
        Self::Mask: Select<T>;

    /// Returns `self` for lanes where it contains a value, and otherwise calls `f`
    /// and returns the result.
    ///
    /// Note that `f` may be called even if every lane is `Some`.
    fn or_else(self, f: impl FnOnce() -> Self) -> Self
    where
        Self::Mask: Select<T>;

    /// Returns `Some` for lanes where exactly one of `self` and `optb` is `Some`,
    /// and `None` otherwise.
    fn xor(self, optb: Self) -> Self
    where
        Self::Mask: Select<T>;

    /// Zips `self` with another option.
    ///
    /// Each lane is `Some` if that lane is `Some` in both `self` and `other`, and `None` otherwise.
    fn zip<U>(
        self,
        other: <Self::Mask as MaskLike>::Option<U>,
    ) -> <Self::Mask as MaskLike>::Option<(T, U)>;
}

impl<T> OptionLike<T> for Option<T> {
    type Mask = bool;

    #[inline(always)]
    fn new(value: T, mask: bool) -> Self {
        mask.then_some(value)
    }

    #[inline(always)]
    fn some(value: T) -> Self {
        Some(value)
    }

    #[inline(always)]
    fn none() -> Self {
        None
    }

    #[inline(always)]
    fn is_some(&self) -> bool {
        Option::is_some(self)
    }

    #[inline(always)]
    fn is_some_and(self, f: impl FnOnce(T) -> bool) -> bool {
        Option::is_some_and(self, f)
    }

    #[inline(always)]
    fn is_none(&self) -> bool {
        Option::is_none(self)
    }

    #[inline(always)]
    fn is_none_or(self, f: impl FnOnce(T) -> bool) -> bool {
        Option::is_none_or(self, f)
    }

    #[inline(always)]
    fn expect(self, msg: &str) -> T {
        Option::expect(self, msg)
    }

    #[inline(always)]
    fn unwrap(self) -> T {
        Option::unwrap(self)
    }

    #[inline(always)]
    fn unwrap_or(self, default: T) -> T {
        Option::unwrap_or(self, default)
    }

    #[inline(always)]
    fn unwrap_or_else(self, f: impl FnOnce() -> T) -> T {
        Option::unwrap_or_else(self, f)
    }

    #[inline(always)]
    fn unwrap_or_default(self) -> T
    where
        T: Default,
    {
        Option::unwrap_or_default(self)
    }

    #[inline(always)]
    fn map<U>(self, f: impl FnOnce(T) -> U) -> Option<U> {
        Option::map(self, f)
    }

    #[inline(always)]
    fn map_or<U>(self, default: U, f: impl FnOnce(T) -> U) -> U {
        Option::map_or(self, default, f)
    }

    #[inline(always)]
    fn map_or_else<U>(self, default: impl FnOnce() -> U, f: impl FnOnce(T) -> U) -> U {
        Option::map_or_else(self, default, f)
    }

    #[inline(always)]
    fn and<U>(self, optb: Option<U>) -> Option<U> {
        Option::and(self, optb)
    }

    #[inline(always)]
    fn and_then<U>(self, f: impl FnOnce(T) -> Option<U>) -> Option<U> {
        Option::and_then(self, f)
    }

    #[inline(always)]
    fn filter(self, predicate: impl FnOnce(&T) -> bool) -> Self {
        Option::filter(self, predicate)
    }

    #[inline(always)]
    fn or(self, optb: Self) -> Self {
        Option::or(self, optb)
    }

    #[inline(always)]
    fn or_else(self, f: impl FnOnce() -> Self) -> Self {
        Option::or_else(self, f)
    }

    #[inline(always)]
    fn xor(self, optb: Self) -> Self {
        Option::xor(self, optb)
    }

    #[inline(always)]
    fn zip<U>(self, other: Option<U>) -> Option<(T, U)> {
        Option::zip(self, other)
    }
}
