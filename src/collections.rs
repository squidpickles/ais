//! Collection types and helpers that hide the difference between allocating and
//! fixed-capacity builds

pub(crate) use imp::*;

/// Text that can hold at least [`Self::CAPACITY`] ASCII characters
pub(crate) trait TextBuffer: FromIterator<char> {
    const CAPACITY: usize;
}

#[cfg(feature = "alloc")]
mod imp {
    extern crate alloc;

    use super::TextBuffer;
    use crate::errors::Result;
    use alloc::string::{String, ToString};
    use alloc::vec::Vec;
    use core::fmt;

    pub type List<T, const N: usize> = Vec<T>;
    pub type Text<const N: usize> = String;
    pub type ErrorMessage = String;

    impl TextBuffer for String {
        const CAPACITY: usize = usize::MAX;
    }

    #[inline]
    pub fn with_capacity<T>(capacity: usize) -> Vec<T> {
        Vec::with_capacity(capacity)
    }

    #[inline]
    pub fn push<T>(list: &mut Vec<T>, item: T) -> Result<()> {
        list.push(item);
        Ok(())
    }

    #[inline]
    pub fn extend_from_slice<T: Clone>(list: &mut Vec<T>, items: &[T]) -> Result<()> {
        list.extend_from_slice(items);
        Ok(())
    }

    #[inline]
    pub fn from_slice<T: Clone>(items: &[T]) -> Result<Vec<T>> {
        Ok(items.to_vec())
    }

    pub fn error_message(_summary: &'static str, detail: fmt::Arguments) -> ErrorMessage {
        detail.to_string()
    }
}

#[cfg(not(feature = "alloc"))]
mod imp {
    use super::TextBuffer;
    use crate::errors::Result;
    use core::fmt;
    use heapless::{String, Vec};

    pub type List<T, const N: usize> = Vec<T, N>;
    pub type Text<const N: usize> = String<N>;
    pub type ErrorMessage = &'static str;

    const FULL: &str = "Data exceeds fixed capacity";

    impl<const N: usize> TextBuffer for String<N> {
        const CAPACITY: usize = N;
    }

    #[inline]
    pub fn with_capacity<T, const N: usize>(_capacity: usize) -> Vec<T, N> {
        Vec::new()
    }

    #[inline]
    pub fn push<T, const N: usize>(list: &mut Vec<T, N>, item: T) -> Result<()> {
        list.push(item).map_err(|_| FULL.into())
    }

    #[inline]
    pub fn extend_from_slice<T: Clone, const N: usize>(
        list: &mut Vec<T, N>,
        items: &[T],
    ) -> Result<()> {
        list.extend_from_slice(items).map_err(|_| FULL.into())
    }

    #[inline]
    pub fn from_slice<T: Clone, const N: usize>(items: &[T]) -> Result<Vec<T, N>> {
        Vec::from_slice(items).map_err(|_| FULL.into())
    }

    pub fn error_message(summary: &'static str, _detail: fmt::Arguments) -> ErrorMessage {
        summary
    }
}
