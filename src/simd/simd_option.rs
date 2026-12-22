use core::ops::{Deref, DerefMut};

use super::{MaskLike, OptionLike, Select};

/// A lane-wise optional value.
///
/// Like an [`Option`], each lane of a [`SimdOption`] is either `Some` and contains a value,
/// or `None`, and does not. Unlike an [`Option`], a [`SimdOption`] can be `Some` in some lanes
/// and `None` in others. It is designed to enable the use of optional values in an [AoSoA] setting,
/// where branching on individual lanes is not possible.
///
/// A [`SimdOption`] stores a value of type `T` along with a mask of type `M`
/// indicating which lanes are `Some`. The contents of `None` lanes are unspecified,
/// and should not be relied upon.
///
/// # Differences from `Option`
///
/// The API of [`SimdOption`] mirrors that of [`Option`] as closely as possible,
/// but there are some important differences:
///
/// - Closures passed to methods like [`map`](Self::map) and [`and_then`](Self::and_then) are
///   always called, even if every lane is `None`, and may be called with the unspecified contents
///   of `None` lanes. Methods like [`unwrap_or_else`](Self::unwrap_or_else) are not lazy.
/// - [`unwrap`](Self::unwrap) and [`expect`](Self::expect) panic if _any_ lane is `None`.
/// - Pattern matching and the `?` operator are not supported.
/// - There is no lane-wise equivalent of [`Result`], so methods like [`Option::ok_or`]
///   are not available.
///
/// # Example
///
/// ```
/// #![feature(portable_simd)]
/// # #[cfg(feature = "portable_simd")]
/// # {
/// use core::simd::{f32x4, mask32x4};
/// use gnum::cmp::NumEq;
/// use gnum::num::Real;
/// use gnum::simd::SimdOption;
///
/// fn try_recip(x: f32x4) -> SimdOption<f32x4, mask32x4> {
///     SimdOption::new(x.recip(), x.num_ne(f32x4::splat(0.0)))
/// }
///
/// let x = f32x4::from_array([1.0, 0.0, 2.0, 0.0]);
/// let recip = try_recip(x);
///
/// assert_eq!(recip.is_some(), mask32x4::from_array([true, false, true, false]));
/// assert_eq!(
///     recip.unwrap_or(f32x4::splat(-1.0)),
///     f32x4::from_array([1.0, -1.0, 0.5, -1.0]),
/// );
/// # }
/// ```
///
/// [AoSoA]: https://en.wikipedia.org/wiki/AoS_and_SoA
#[derive(Clone, Copy, Debug)]
pub struct SimdOption<T, M> {
    value: T,
    mask: M,
}

impl<T, M: MaskLike> SimdOption<T, M> {
    /////////////////////////////////////////////////////////////////////////
    // Constructors
    /////////////////////////////////////////////////////////////////////////

    /// Creates a new option from a value and a mask.
    ///
    /// Each lane is `Some` if the corresponding lane of `mask` is `true`, and `None` otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(
    ///     f32x4::from_array([1.0, 2.0, 3.0, 4.0]),
    ///     mask32x4::from_array([true, false, true, false]),
    /// );
    /// assert_eq!(x.is_some(), mask32x4::from_array([true, false, true, false]));
    /// # }
    /// ```
    #[inline]
    #[must_use = "method returns a new option and does not mutate the original value"]
    pub const fn new(value: T, mask: M) -> Self {
        Self { value, mask }
    }

    /// Creates a new option where every lane is `Some`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x: SimdOption<f32x4, mask32x4> = SimdOption::some(f32x4::splat(2.0));
    /// assert_eq!(x.is_some(), mask32x4::splat(true));
    /// # }
    /// ```
    #[inline]
    #[must_use = "method returns a new option and does not mutate the original value"]
    pub const fn some(value: T) -> Self {
        Self {
            value,
            mask: M::TRUE,
        }
    }

    /// Creates a new option where every lane is `None`.
    ///
    /// The contents of the option are set to [`T::default()`](Default::default).
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x: SimdOption<f32x4, mask32x4> = SimdOption::none();
    /// assert_eq!(x.is_none(), mask32x4::splat(true));
    /// # }
    /// ```
    #[inline]
    #[must_use = "method returns a new option and does not mutate the original value"]
    pub fn none() -> Self
    where
        T: Default,
    {
        Self {
            value: T::default(),
            mask: M::FALSE,
        }
    }

    /// Returns the contained value and the mask indicating which lanes are `Some`.
    ///
    /// The contents of `None` lanes are unspecified, and should not be relied upon.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let mask = mask32x4::from_array([true, false, true, false]);
    /// let x = SimdOption::new(f32x4::splat(2.0), mask);
    /// assert_eq!(x.into_parts(), (f32x4::splat(2.0), mask));
    /// # }
    /// ```
    #[inline]
    #[must_use = "method returns the contents of the option and does not mutate the original value"]
    pub fn into_parts(self) -> (T, M) {
        (self.value, self.mask)
    }

    /////////////////////////////////////////////////////////////////////////
    // Querying the contained values
    /////////////////////////////////////////////////////////////////////////

    /// Returns a mask that is `true` for each lane that is `Some`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// assert_eq!(x.is_some(), mask32x4::from_array([true, false, true, false]));
    /// # }
    /// ```
    #[inline]
    #[must_use = "if you intended to assert that this has a value, consider `.unwrap()` instead"]
    pub const fn is_some(&self) -> M {
        self.mask
    }

    /// Returns a mask that is `true` for each lane that is `Some`
    /// and whose value matches a predicate.
    ///
    /// Note that `f` is always called, even if every lane is `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::cmp::NumOrd;
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(
    ///     f32x4::from_array([1.0, 2.0, 3.0, 4.0]),
    ///     mask32x4::from_array([true, true, false, false]),
    /// );
    /// assert_eq!(
    ///     x.is_some_and(|x| x.num_gt(f32x4::splat(1.5))),
    ///     mask32x4::from_array([false, true, false, false]),
    /// );
    /// # }
    /// ```
    #[inline]
    #[must_use = "method returns a new mask and does not mutate the original value"]
    pub fn is_some_and(self, f: impl FnOnce(T) -> M) -> M {
        self.mask & f(self.value)
    }

    /// Returns a mask that is `true` for each lane that is `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// assert_eq!(x.is_none(), mask32x4::from_array([false, true, false, true]));
    /// # }
    /// ```
    #[inline]
    #[must_use = "if you intended to assert that this doesn't have a value, consider \
                  wrapping this in an `assert!()` instead"]
    pub fn is_none(&self) -> M {
        !self.mask
    }

    /// Returns a mask that is `true` for each lane that is `None`
    /// or whose value matches a predicate.
    ///
    /// Note that `f` is always called, even if every lane is `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::cmp::NumOrd;
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(
    ///     f32x4::from_array([1.0, 2.0, 3.0, 4.0]),
    ///     mask32x4::from_array([true, true, false, false]),
    /// );
    /// assert_eq!(
    ///     x.is_none_or(|x| x.num_gt(f32x4::splat(1.5))),
    ///     mask32x4::from_array([false, true, true, true]),
    /// );
    /// # }
    /// ```
    #[inline]
    #[must_use = "method returns a new mask and does not mutate the original value"]
    pub fn is_none_or(self, f: impl FnOnce(T) -> M) -> M {
        !self.mask | f(self.value)
    }

    /////////////////////////////////////////////////////////////////////////
    // Adapter for working with references
    /////////////////////////////////////////////////////////////////////////

    /// Converts from `&SimdOption<T, M>` to `SimdOption<&T, M>`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// let y: SimdOption<&f32x4, mask32x4> = x.as_ref();
    /// assert_eq!(y.is_some(), x.is_some());
    /// # }
    /// ```
    #[inline]
    pub const fn as_ref(&self) -> SimdOption<&T, M> {
        SimdOption {
            value: &self.value,
            mask: self.mask,
        }
    }

    /// Converts from `&mut SimdOption<T, M>` to `SimdOption<&mut T, M>`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::{Select, SimdOption};
    ///
    /// let mut x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// let (value, mask) = x.as_mut().into_parts();
    /// *value = mask.select(f32x4::splat(42.0), *value);
    /// assert_eq!(x.unwrap_or(f32x4::splat(0.0)), f32x4::from_array([42.0, 0.0, 42.0, 0.0]));
    /// # }
    /// ```
    #[inline]
    pub const fn as_mut(&mut self) -> SimdOption<&mut T, M> {
        SimdOption {
            value: &mut self.value,
            mask: self.mask,
        }
    }

    /////////////////////////////////////////////////////////////////////////
    // Getting to contained values
    /////////////////////////////////////////////////////////////////////////

    /// Returns the contained `Some` value, consuming the `self` value.
    ///
    /// # Panics
    ///
    /// Panics if any lane is `None` with a custom panic message provided by `msg`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x: SimdOption<f32x4, mask32x4> = SimdOption::some(f32x4::splat(2.0));
    /// assert_eq!(x.expect("values should be valid"), f32x4::splat(2.0));
    /// # }
    /// ```
    ///
    /// ```should_panic
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, true]));
    /// x.expect("values should be valid"); // panics with `values should be valid`
    /// # }
    /// # #[cfg(not(feature = "portable_simd"))]
    /// # panic!();
    /// ```
    #[inline]
    #[track_caller]
    pub fn expect(self, msg: &str) -> T {
        if !self.mask.all() {
            expect_failed(msg);
        }
        self.value
    }

    /// Returns the contained `Some` value, consuming the `self` value.
    ///
    /// Because this function may panic, its use is generally discouraged.
    /// Panics are meant for unrecoverable errors, and may abort the entire program.
    ///
    /// Instead, prefer to handle the `None` lanes explicitly, or call
    /// [`unwrap_or`], [`unwrap_or_else`], or [`unwrap_or_default`].
    ///
    /// [`unwrap_or`]: Self::unwrap_or
    /// [`unwrap_or_else`]: Self::unwrap_or_else
    /// [`unwrap_or_default`]: Self::unwrap_or_default
    ///
    /// # Panics
    ///
    /// Panics if any lane is `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x: SimdOption<f32x4, mask32x4> = SimdOption::some(f32x4::splat(2.0));
    /// assert_eq!(x.unwrap(), f32x4::splat(2.0));
    /// # }
    /// ```
    ///
    /// ```should_panic
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, true]));
    /// assert_eq!(x.unwrap(), f32x4::splat(2.0)); // fails
    /// # }
    /// # #[cfg(not(feature = "portable_simd"))]
    /// # panic!();
    /// ```
    #[inline]
    #[track_caller]
    pub fn unwrap(self) -> T {
        if !self.mask.all() {
            unwrap_failed();
        }
        self.value
    }

    /// Returns the contained `Some` value or a provided default.
    ///
    /// For each lane, this chooses the contained value if the lane is `Some`,
    /// and the corresponding lane of `default` if the lane is `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// assert_eq!(x.unwrap_or(f32x4::splat(-1.0)), f32x4::from_array([2.0, -1.0, 2.0, -1.0]));
    /// # }
    /// ```
    #[inline]
    pub fn unwrap_or(self, default: T) -> T
    where
        M: Select<T>,
    {
        self.mask.select(self.value, default)
    }

    /// Returns the contained `Some` value or computes it from a closure.
    ///
    /// Note that `f` is always called, even if every lane is `Some`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let k = f32x4::splat(10.0);
    /// let x = SimdOption::new(f32x4::splat(4.0), mask32x4::from_array([true, false, true, false]));
    /// assert_eq!(x.unwrap_or_else(|| k * k), f32x4::from_array([4.0, 100.0, 4.0, 100.0]));
    /// # }
    /// ```
    #[inline]
    pub fn unwrap_or_else(self, f: impl FnOnce() -> T) -> T
    where
        M: Select<T>,
    {
        self.mask.select(self.value, f())
    }

    /// Returns the contained `Some` value or a default.
    ///
    /// For each lane, this chooses the contained value if the lane is `Some`,
    /// and the corresponding lane of [`T::default()`](Default::default) if the lane is `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// assert_eq!(x.unwrap_or_default(), f32x4::from_array([2.0, 0.0, 2.0, 0.0]));
    /// # }
    /// ```
    #[inline]
    pub fn unwrap_or_default(self) -> T
    where
        T: Default,
        M: Select<T>,
    {
        self.mask.select(self.value, T::default())
    }

    /////////////////////////////////////////////////////////////////////////
    // Transforming contained values
    /////////////////////////////////////////////////////////////////////////

    /// Maps a `SimdOption<T, M>` to a `SimdOption<U, M>` by applying a function
    /// to a contained value, preserving the `None` lanes.
    ///
    /// Note that `f` is always called, even if every lane is `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// let y = x.map(|x| x * f32x4::splat(3.0));
    /// assert_eq!(y.is_some(), x.is_some());
    /// assert_eq!(y.unwrap_or(f32x4::splat(0.0)), f32x4::from_array([6.0, 0.0, 6.0, 0.0]));
    /// # }
    /// ```
    #[inline]
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> SimdOption<U, M> {
        SimdOption {
            value: f(self.value),
            mask: self.mask,
        }
    }

    /// Returns the provided default result for `None` lanes,
    /// or applies a function to the contained value for `Some` lanes.
    ///
    /// Note that `f` is always called, even if every lane is `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// assert_eq!(
    ///     x.map_or(f32x4::splat(42.0), |x| x * f32x4::splat(3.0)),
    ///     f32x4::from_array([6.0, 42.0, 6.0, 42.0]),
    /// );
    /// # }
    /// ```
    #[inline]
    pub fn map_or<U>(self, default: U, f: impl FnOnce(T) -> U) -> U
    where
        M: Select<U>,
    {
        self.mask.select(f(self.value), default)
    }

    /// Computes a default function result for `None` lanes,
    /// or applies a different function to the contained value for `Some` lanes.
    ///
    /// Note that both `default` and `f` are always called, regardless of which lanes are `Some`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let k = f32x4::splat(21.0);
    /// let x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// assert_eq!(
    ///     x.map_or_else(|| k + k, |x| x * f32x4::splat(3.0)),
    ///     f32x4::from_array([6.0, 42.0, 6.0, 42.0]),
    /// );
    /// # }
    /// ```
    #[inline]
    pub fn map_or_else<U>(self, default: impl FnOnce() -> U, f: impl FnOnce(T) -> U) -> U
    where
        M: Select<U>,
    {
        self.mask.select(f(self.value), default())
    }

    /// Converts from `SimdOption<T, M>` (or `&SimdOption<T, M>`) to `SimdOption<&T::Target, M>`.
    ///
    /// Leaves the original option in-place, creating a new one with a reference
    /// to the original one, additionally coercing the contents via [`Deref`].
    #[inline]
    pub fn as_deref(&self) -> SimdOption<&T::Target, M>
    where
        T: Deref,
    {
        SimdOption {
            value: self.value.deref(),
            mask: self.mask,
        }
    }

    /// Converts from `SimdOption<T, M>` (or `&mut SimdOption<T, M>`) to
    /// `SimdOption<&mut T::Target, M>`.
    ///
    /// Leaves the original option in-place, creating a new one containing a mutable reference
    /// to the inner type's [`Deref::Target`] type.
    #[inline]
    pub fn as_deref_mut(&mut self) -> SimdOption<&mut T::Target, M>
    where
        T: DerefMut,
    {
        SimdOption {
            value: self.value.deref_mut(),
            mask: self.mask,
        }
    }

    /////////////////////////////////////////////////////////////////////////
    // Boolean operations on the values, eager and lazy
    /////////////////////////////////////////////////////////////////////////

    /// Returns `None` for lanes where `self` is `None`, and `optb` otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4, u32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, true, false, false]));
    /// let y = SimdOption::new(u32x4::splat(3), mask32x4::from_array([true, false, true, false]));
    /// let z = x.and(y);
    /// assert_eq!(z.is_some(), mask32x4::from_array([true, false, false, false]));
    /// assert_eq!(z.unwrap_or(u32x4::splat(0)), u32x4::from_array([3, 0, 0, 0]));
    /// # }
    /// ```
    #[inline]
    pub fn and<U>(self, optb: SimdOption<U, M>) -> SimdOption<U, M> {
        SimdOption {
            value: optb.value,
            mask: self.mask & optb.mask,
        }
    }

    /// Returns `None` for lanes where `self` is `None`, and otherwise calls `f`
    /// with the wrapped value and returns the result.
    ///
    /// Some languages call this operation flatmap.
    ///
    /// Note that `f` is always called, even if every lane is `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::cmp::{NumEq, NumOrd};
    /// use gnum::num::Real;
    /// use gnum::simd::SimdOption;
    ///
    /// fn try_sqrt(x: f32x4) -> SimdOption<f32x4, mask32x4> {
    ///     SimdOption::new(x.sqrt(), x.num_ge(f32x4::splat(0.0)))
    /// }
    ///
    /// fn try_recip(x: f32x4) -> SimdOption<f32x4, mask32x4> {
    ///     SimdOption::new(x.recip(), x.num_ne(f32x4::splat(0.0)))
    /// }
    ///
    /// let x = f32x4::from_array([4.0, -4.0, 0.0, 16.0]);
    /// let y = try_sqrt(x).and_then(try_recip);
    /// assert_eq!(y.is_some(), mask32x4::from_array([true, false, false, true]));
    /// assert_eq!(y.unwrap_or(f32x4::splat(0.0)), f32x4::from_array([0.5, 0.0, 0.0, 0.25]));
    /// # }
    /// ```
    #[inline]
    pub fn and_then<U>(self, f: impl FnOnce(T) -> SimdOption<U, M>) -> SimdOption<U, M> {
        let mask = self.mask;
        let result = f(self.value);
        SimdOption {
            value: result.value,
            mask: mask & result.mask,
        }
    }

    /// Returns `None` for lanes where `self` is `None`, and otherwise calls `predicate`
    /// with the wrapped value. Each lane is `Some` if `predicate` returns `true` for that lane,
    /// and `None` otherwise.
    ///
    /// Note that `predicate` is always called, even if every lane is `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::cmp::NumOrd;
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(
    ///     f32x4::from_array([1.0, 2.0, 3.0, 4.0]),
    ///     mask32x4::from_array([true, true, false, false]),
    /// );
    /// let y = x.filter(|x| x.num_gt(f32x4::splat(1.5)));
    /// assert_eq!(y.is_some(), mask32x4::from_array([false, true, false, false]));
    /// # }
    /// ```
    #[inline]
    pub fn filter(self, predicate: impl FnOnce(&T) -> M) -> Self {
        let mask = self.mask & predicate(&self.value);
        Self {
            value: self.value,
            mask,
        }
    }

    /// Returns `self` for lanes where it contains a value, and `optb` otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(1.0), mask32x4::from_array([true, true, false, false]));
    /// let y = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// let z = x.or(y);
    /// assert_eq!(z.is_some(), mask32x4::from_array([true, true, true, false]));
    /// assert_eq!(z.unwrap_or(f32x4::splat(0.0)), f32x4::from_array([1.0, 1.0, 2.0, 0.0]));
    /// # }
    /// ```
    #[inline]
    pub fn or(self, optb: Self) -> Self
    where
        M: Select<T>,
    {
        Self {
            value: self.mask.select(self.value, optb.value),
            mask: self.mask | optb.mask,
        }
    }

    /// Returns `self` for lanes where it contains a value, and otherwise calls `f`
    /// and returns the result.
    ///
    /// Note that `f` is always called, even if every lane is `Some`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(1.0), mask32x4::from_array([true, true, false, false]));
    /// let z = x.or_else(|| {
    ///     SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]))
    /// });
    /// assert_eq!(z.is_some(), mask32x4::from_array([true, true, true, false]));
    /// assert_eq!(z.unwrap_or(f32x4::splat(0.0)), f32x4::from_array([1.0, 1.0, 2.0, 0.0]));
    /// # }
    /// ```
    #[inline]
    pub fn or_else(self, f: impl FnOnce() -> Self) -> Self
    where
        M: Select<T>,
    {
        self.or(f())
    }

    /// Returns `Some` for lanes where exactly one of `self` and `optb` is `Some`,
    /// and `None` otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(1.0), mask32x4::from_array([true, true, false, false]));
    /// let y = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// let z = x.xor(y);
    /// assert_eq!(z.is_some(), mask32x4::from_array([false, true, true, false]));
    /// assert_eq!(z.unwrap_or(f32x4::splat(0.0)), f32x4::from_array([0.0, 1.0, 2.0, 0.0]));
    /// # }
    /// ```
    #[inline]
    pub fn xor(self, optb: Self) -> Self
    where
        M: Select<T>,
    {
        Self {
            value: self.mask.select(self.value, optb.value),
            mask: self.mask ^ optb.mask,
        }
    }

    /////////////////////////////////////////////////////////////////////////
    // Entry-like operations to insert a value and return a reference
    /////////////////////////////////////////////////////////////////////////

    /// Inserts `value` into the option, then returns a mutable reference to it.
    ///
    /// Every lane of the option becomes `Some`. If the option already contains a value,
    /// the old value is dropped.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let mut opt: SimdOption<f32x4, mask32x4> = SimdOption::none();
    /// let val = opt.insert(f32x4::splat(1.0));
    /// assert_eq!(*val, f32x4::splat(1.0));
    /// *val = f32x4::splat(3.0);
    /// assert_eq!(opt.unwrap(), f32x4::splat(3.0));
    /// # }
    /// ```
    #[inline]
    pub fn insert(&mut self, value: T) -> &mut T {
        self.value = value;
        self.mask = M::TRUE;
        &mut self.value
    }

    /// Inserts `value` into the `None` lanes of the option,
    /// then returns a mutable reference to the contained value.
    ///
    /// Every lane of the option becomes `Some`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let mut x = SimdOption::new(f32x4::splat(1.0), mask32x4::from_array([true, false, true, false]));
    /// let y = x.get_or_insert(f32x4::splat(5.0));
    /// assert_eq!(*y, f32x4::from_array([1.0, 5.0, 1.0, 5.0]));
    /// *y = f32x4::splat(7.0);
    /// assert_eq!(x.unwrap(), f32x4::splat(7.0));
    /// # }
    /// ```
    #[inline]
    pub fn get_or_insert(&mut self, value: T) -> &mut T
    where
        T: Copy,
        M: Select<T>,
    {
        self.value = self.mask.select(self.value, value);
        self.mask = M::TRUE;
        &mut self.value
    }

    /// Inserts the default value into the `None` lanes of the option,
    /// then returns a mutable reference to the contained value.
    ///
    /// Every lane of the option becomes `Some`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let mut x = SimdOption::new(f32x4::splat(1.0), mask32x4::from_array([true, false, true, false]));
    /// assert_eq!(*x.get_or_insert_default(), f32x4::from_array([1.0, 0.0, 1.0, 0.0]));
    /// # }
    /// ```
    #[inline]
    pub fn get_or_insert_default(&mut self) -> &mut T
    where
        T: Copy + Default,
        M: Select<T>,
    {
        self.get_or_insert(T::default())
    }

    /// Inserts a value computed from `f` into the `None` lanes of the option,
    /// then returns a mutable reference to the contained value.
    ///
    /// Every lane of the option becomes `Some`.
    ///
    /// Note that `f` is always called, even if every lane is `Some`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let mut x = SimdOption::new(f32x4::splat(1.0), mask32x4::from_array([true, false, true, false]));
    /// let y = x.get_or_insert_with(|| f32x4::splat(5.0));
    /// assert_eq!(*y, f32x4::from_array([1.0, 5.0, 1.0, 5.0]));
    /// # }
    /// ```
    #[inline]
    pub fn get_or_insert_with(&mut self, f: impl FnOnce() -> T) -> &mut T
    where
        T: Copy,
        M: Select<T>,
    {
        self.get_or_insert(f())
    }

    /////////////////////////////////////////////////////////////////////////
    // Misc
    /////////////////////////////////////////////////////////////////////////

    /// Takes the value out of the option, leaving a `None` in its place.
    ///
    /// The contents of the option are set to [`T::default()`](Default::default).
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let mut x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// let y = x.take();
    /// assert_eq!(x.is_none(), mask32x4::splat(true));
    /// assert_eq!(y.is_some(), mask32x4::from_array([true, false, true, false]));
    /// # }
    /// ```
    #[inline]
    pub fn take(&mut self) -> Self
    where
        T: Default,
    {
        core::mem::take(self)
    }

    /// Takes the value out of the option, but only for lanes where the predicate
    /// evaluates to `true` on a mutable reference to the value.
    ///
    /// In other words, replaces the lanes of `self` with `None` where the predicate returns `true`.
    /// This method operates similar to [`SimdOption::take`] but conditional.
    ///
    /// Note that `predicate` is always called, even if every lane is `None`.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::cmp::NumOrd;
    /// use gnum::simd::SimdOption;
    ///
    /// let mut x = SimdOption::new(
    ///     f32x4::from_array([1.0, 2.0, 3.0, 4.0]),
    ///     mask32x4::from_array([true, true, true, false]),
    /// );
    /// let taken = x.take_if(|v| v.num_ge(f32x4::splat(2.0)));
    /// assert_eq!(x.is_some(), mask32x4::from_array([true, false, false, false]));
    /// assert_eq!(taken.is_some(), mask32x4::from_array([false, true, true, false]));
    /// # }
    /// ```
    #[inline]
    pub fn take_if(&mut self, predicate: impl FnOnce(&mut T) -> M) -> Self
    where
        T: Clone,
    {
        let taken = self.mask & predicate(&mut self.value);
        self.mask = self.mask & !taken;
        Self {
            value: self.value.clone(),
            mask: taken,
        }
    }

    /// Replaces the actual value in the option by the value given in parameter,
    /// returning the old value, leaving a `Some` in every lane without deinitializing either one.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let mut x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// let old = x.replace(f32x4::splat(5.0));
    /// assert_eq!(x.unwrap(), f32x4::splat(5.0));
    /// assert_eq!(old.is_some(), mask32x4::from_array([true, false, true, false]));
    /// # }
    /// ```
    #[inline]
    pub fn replace(&mut self, value: T) -> Self {
        Self {
            value: core::mem::replace(&mut self.value, value),
            mask: core::mem::replace(&mut self.mask, M::TRUE),
        }
    }

    /// Zips `self` with another `SimdOption`.
    ///
    /// Each lane is `Some` if that lane is `Some` in both `self` and `other`, and `None` otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4, u32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(1.0), mask32x4::from_array([true, true, false, false]));
    /// let y = SimdOption::new(u32x4::splat(2), mask32x4::from_array([true, false, true, false]));
    /// let z = x.zip(y);
    /// assert_eq!(z.is_some(), mask32x4::from_array([true, false, false, false]));
    /// # }
    /// ```
    #[inline]
    pub fn zip<U>(self, other: SimdOption<U, M>) -> SimdOption<(T, U), M> {
        SimdOption {
            value: (self.value, other.value),
            mask: self.mask & other.mask,
        }
    }
}

impl<T, U, M: MaskLike> SimdOption<(T, U), M> {
    /// Unzips an option containing a tuple of two options.
    ///
    /// The lanes of both returned options are `Some` if the corresponding lane of `self` is `Some`,
    /// and `None` otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4, u32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let mask = mask32x4::from_array([true, false, true, false]);
    /// let x = SimdOption::new((f32x4::splat(1.0), u32x4::splat(2)), mask);
    /// let (a, b) = x.unzip();
    /// assert_eq!(a.is_some(), mask);
    /// assert_eq!(b.is_some(), mask);
    /// # }
    /// ```
    #[inline]
    pub fn unzip(self) -> (SimdOption<T, M>, SimdOption<U, M>) {
        let (a, b) = self.value;
        (
            SimdOption {
                value: a,
                mask: self.mask,
            },
            SimdOption {
                value: b,
                mask: self.mask,
            },
        )
    }
}

impl<T, M: MaskLike> SimdOption<&T, M> {
    /// Maps a `SimdOption<&T, M>` to a `SimdOption<T, M>` by copying the contents of the option.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// let opt_x: SimdOption<&f32x4, mask32x4> = x.as_ref();
    /// let copied: SimdOption<f32x4, mask32x4> = opt_x.copied();
    /// assert_eq!(copied.is_some(), x.is_some());
    /// # }
    /// ```
    #[inline]
    #[must_use = "`self` will be dropped if the result is not used"]
    pub const fn copied(self) -> SimdOption<T, M>
    where
        T: Copy,
    {
        SimdOption {
            value: *self.value,
            mask: self.mask,
        }
    }

    /// Maps a `SimdOption<&T, M>` to a `SimdOption<T, M>` by cloning the contents of the option.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let x = SimdOption::new(f32x4::splat(2.0), mask32x4::from_array([true, false, true, false]));
    /// let opt_x: SimdOption<&f32x4, mask32x4> = x.as_ref();
    /// let cloned: SimdOption<f32x4, mask32x4> = opt_x.cloned();
    /// assert_eq!(cloned.is_some(), x.is_some());
    /// # }
    /// ```
    #[inline]
    #[must_use = "`self` will be dropped if the result is not used"]
    pub fn cloned(self) -> SimdOption<T, M>
    where
        T: Clone,
    {
        SimdOption {
            value: self.value.clone(),
            mask: self.mask,
        }
    }
}

impl<T, M: MaskLike> SimdOption<&mut T, M> {
    /// Maps a `SimdOption<&mut T, M>` to a `SimdOption<T, M>` by copying the contents of the option.
    #[inline]
    #[must_use = "`self` will be dropped if the result is not used"]
    pub const fn copied(self) -> SimdOption<T, M>
    where
        T: Copy,
    {
        SimdOption {
            value: *self.value,
            mask: self.mask,
        }
    }

    /// Maps a `SimdOption<&mut T, M>` to a `SimdOption<T, M>` by cloning the contents of the option.
    #[inline]
    #[must_use = "`self` will be dropped if the result is not used"]
    pub fn cloned(self) -> SimdOption<T, M>
    where
        T: Clone,
    {
        SimdOption {
            value: self.value.clone(),
            mask: self.mask,
        }
    }
}

impl<T, M: MaskLike> SimdOption<SimdOption<T, M>, M> {
    /// Converts from `SimdOption<SimdOption<T, M>, M>` to `SimdOption<T, M>`.
    ///
    /// Each lane is `Some` if that lane is `Some` in both the outer and inner option,
    /// and `None` otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// #![feature(portable_simd)]
    /// # #[cfg(feature = "portable_simd")]
    /// # {
    /// use core::simd::{f32x4, mask32x4};
    /// use gnum::simd::SimdOption;
    ///
    /// let inner = SimdOption::new(f32x4::splat(1.0), mask32x4::from_array([true, true, false, false]));
    /// let outer = SimdOption::new(inner, mask32x4::from_array([true, false, true, false]));
    /// assert_eq!(outer.flatten().is_some(), mask32x4::from_array([true, false, false, false]));
    /// # }
    /// ```
    #[inline]
    pub fn flatten(self) -> SimdOption<T, M> {
        SimdOption {
            value: self.value.value,
            mask: self.mask & self.value.mask,
        }
    }
}

impl<T: Default, M: MaskLike> Default for SimdOption<T, M> {
    /// Returns an option where every lane is `None`.
    ///
    /// The contents of the option are set to [`T::default()`](Default::default).
    #[inline]
    fn default() -> Self {
        Self::none()
    }
}

impl<T, M: MaskLike> From<T> for SimdOption<T, M> {
    /// Moves `val` into a new option where every lane is `Some`.
    #[inline]
    fn from(val: T) -> Self {
        Self::some(val)
    }
}

impl<T: Default> From<Option<T>> for SimdOption<T, bool> {
    /// Converts an [`Option`] into a single-lane [`SimdOption`].
    ///
    /// For `None`, the contents of the option are set to [`T::default()`](Default::default).
    #[inline]
    fn from(val: Option<T>) -> Self {
        match val {
            Some(value) => Self::some(value),
            None => Self::none(),
        }
    }
}

impl<T> From<SimdOption<T, bool>> for Option<T> {
    /// Converts a single-lane [`SimdOption`] into an [`Option`].
    #[inline]
    fn from(val: SimdOption<T, bool>) -> Self {
        val.mask.then_some(val.value)
    }
}

impl<T, M: MaskLike<Option<T> = Self>> OptionLike<T> for SimdOption<T, M> {
    type Mask = M;

    #[inline(always)]
    fn new(value: T, mask: M) -> Self {
        SimdOption::new(value, mask)
    }

    #[inline(always)]
    fn some(value: T) -> Self {
        SimdOption::some(value)
    }

    #[inline(always)]
    fn none() -> Self
    where
        T: Default,
    {
        SimdOption::none()
    }

    #[inline(always)]
    fn is_some(&self) -> M {
        SimdOption::is_some(self)
    }

    #[inline(always)]
    fn is_some_and(self, f: impl FnOnce(T) -> M) -> M {
        SimdOption::is_some_and(self, f)
    }

    #[inline(always)]
    fn is_none(&self) -> M {
        SimdOption::is_none(self)
    }

    #[inline(always)]
    fn is_none_or(self, f: impl FnOnce(T) -> M) -> M {
        SimdOption::is_none_or(self, f)
    }

    #[inline(always)]
    fn expect(self, msg: &str) -> T {
        SimdOption::expect(self, msg)
    }

    #[inline(always)]
    fn unwrap(self) -> T {
        SimdOption::unwrap(self)
    }

    #[inline(always)]
    fn unwrap_or(self, default: T) -> T
    where
        M: Select<T>,
    {
        SimdOption::unwrap_or(self, default)
    }

    #[inline(always)]
    fn unwrap_or_else(self, f: impl FnOnce() -> T) -> T
    where
        M: Select<T>,
    {
        SimdOption::unwrap_or_else(self, f)
    }

    #[inline(always)]
    fn unwrap_or_default(self) -> T
    where
        T: Default,
        M: Select<T>,
    {
        SimdOption::unwrap_or_default(self)
    }

    #[inline(always)]
    fn map<U>(self, f: impl FnOnce(T) -> U) -> M::Option<U> {
        OptionLike::new(f(self.value), self.mask)
    }

    #[inline(always)]
    fn map_or<U>(self, default: U, f: impl FnOnce(T) -> U) -> U
    where
        M: Select<U>,
    {
        SimdOption::map_or(self, default, f)
    }

    #[inline(always)]
    fn map_or_else<U>(self, default: impl FnOnce() -> U, f: impl FnOnce(T) -> U) -> U
    where
        M: Select<U>,
    {
        SimdOption::map_or_else(self, default, f)
    }

    #[inline(always)]
    fn and<U>(self, optb: M::Option<U>) -> M::Option<U> {
        optb.filter(|_| self.mask)
    }

    #[inline(always)]
    fn and_then<U>(self, f: impl FnOnce(T) -> M::Option<U>) -> M::Option<U> {
        let mask = self.mask;
        f(self.value).filter(|_| mask)
    }

    #[inline(always)]
    fn filter(self, predicate: impl FnOnce(&T) -> M) -> Self {
        SimdOption::filter(self, predicate)
    }

    #[inline(always)]
    fn or(self, optb: Self) -> Self
    where
        M: Select<T>,
    {
        SimdOption::or(self, optb)
    }

    #[inline(always)]
    fn or_else(self, f: impl FnOnce() -> Self) -> Self
    where
        M: Select<T>,
    {
        SimdOption::or_else(self, f)
    }

    #[inline(always)]
    fn xor(self, optb: Self) -> Self
    where
        M: Select<T>,
    {
        SimdOption::xor(self, optb)
    }

    #[inline(always)]
    fn zip<U>(self, other: M::Option<U>) -> M::Option<(T, U)> {
        let mask = self.mask;
        let value = self.value;
        other.map(|other| (value, other)).filter(|_| mask)
    }
}

#[cold]
#[inline(never)]
#[track_caller]
const fn unwrap_failed() -> ! {
    panic!("called `SimdOption::unwrap()` on a value with `None` lanes")
}

#[cold]
#[inline(never)]
#[track_caller]
fn expect_failed(msg: &str) -> ! {
    panic!("{msg}")
}
