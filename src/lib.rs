//! [![github]](https://github.com/dtolnay/opt-level)&ensp;[![crates-io]](https://crates.io/crates/opt-level)&ensp;[![docs-rs]](https://docs.rs/opt-level)
//!
//! [github]: https://img.shields.io/badge/github-8da0cb?style=for-the-badge&labelColor=555555&logo=github
//! [crates-io]: https://img.shields.io/badge/crates.io-fc8d62?style=for-the-badge&labelColor=555555&logo=rust
//! [docs-rs]: https://img.shields.io/badge/docs.rs-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs
//!
//! <br>
//!
//! Get the value of rustc's `-Copt-level=` flag at runtime.
//!
//! Useful for sizing tests to run fewer iterations in slow build modes.
//!
//! According to <https://doc.rust-lang.org/cargo/reference/profiles.html#opt-level>
//! the possible values are:
//!
//! - `0`: no optimizations
//! - `1`: basic optimizations
//! - `2`: some optimizations
//! - `3`: all optimizations
//! - `s`: optimize for binary size
//! - `z`: optimize for binary size, but also turn off loop vectorization
//!
//! # Example
//!
//! ```
//! use rand::rngs::{SmallRng, SysRng};
//! use rand::{Rng as _, SeedableRng as _};
//!
//! const N: usize = if cfg!(miri) {
//!     500
//! } else if let b"0" = opt_level::OPT_LEVEL.as_bytes() {
//!     1_000_000
//! } else {
//!     100_000_000
//! };
//!
//! # const _: &str = stringify! {
//! #[test]
//! # };
//! fn random_test() {
//!     let mut rng = SmallRng::try_from_rng(&mut SysRng).unwrap();
//!
//!     for _ in 0..N {
//!         let bits = rng.next_u64();
//! # const _: &str = stringify! {
//!         ...
//!         assert_eq!(..., ...);
//! # };
//!     }
//! }
//! ```

#![cfg_attr(not(test), no_std)]
#![doc(html_root_url = "https://docs.rs/opt-level/1.0.1")]
#![allow(clippy::test_attr_in_doctest)]

use core::fmt;

#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OptLevel {
    O0,
    O1,
    O2,
    O3,
    Size,
    ZSize
}

impl OptLevel {
    pub const CURRENT: Self = Self::from_byte(OPT_LEVEL.as_bytes()[0]);

    const fn from_byte(s: u8) -> Self {
        match s {
            b'0' => Self::O0,
            b'1' => Self::O1,
            b'2' => Self::O2,
            b'3' => Self::O3,
            b's' => Self::Size,
            b'z' => Self::ZSize,
            _ => unreachable!()
        }
    }

    #[must_use]
    pub const fn as_char(&self) -> char {
        match self {
            Self::O0 => '0',
            Self::O1 => '1',
            Self::O2 => '2',
            Self::O3 => '3',
            Self::Size => 's',
            Self::ZSize => 'z',
        }
    }

    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::O0 => "0",
            Self::O1 => "1",
            Self::O2 => "2",
            Self::O3 => "3",
            Self::Size => "s",
            Self::ZSize => "z",
        }
    }
}

impl fmt::Display for OptLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{s}", s = self.as_str())
    }
}

pub const OPT_LEVEL: &str = include_str!(concat!(env!("OUT_DIR"), "/opt-level"));

#[cfg(test)]
mod tests {
    use crate::{OPT_LEVEL, OptLevel};

    #[test]
    fn opt_level_is_valid() {
        assert!(
            ["0", "1", "2", "3", "s", "z"].contains(&OPT_LEVEL)
        );
    }

    #[test]
    fn opt_level_eq_enum() {
        assert_eq!(OptLevel::CURRENT.as_str(), OPT_LEVEL);
        assert_eq!(format!("{s}", s = OptLevel::CURRENT), OPT_LEVEL);
    }
}