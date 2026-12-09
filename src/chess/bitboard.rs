use crate::chess::*;
use crate::chess::helpers::bitboard;

use core::fmt;
use core::ops::*;
use std::iter::FusedIterator;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Hash, Debug)]
#[repr(transparent)]
/// A bitboard, represented by [u64].
/// For more information, see <https://www.chessprogramming.org/Bitboards>
pub struct Bitboard(
    /// The inner bit representation.
    pub u64,
);

macro_rules! impl_bitwise_ops {
    ($($trait:ident, $fn:ident;)*) => {$(
        impl $trait for Bitboard {
            type Output = Self;

            #[inline(always)]
            fn $fn(self, rhs: Self) -> Self::Output {
                Self($trait::$fn(self.0, rhs.0))
            }
        }
    )*};
}

impl_bitwise_ops! {
    BitAnd, bitand;
    BitOr, bitor;
    BitXor, bitxor;
}

macro_rules! impl_bitwise_assign_ops {
    ($($trait:ident, $fn:ident;)*) => {$(
        impl $trait for Bitboard {

            #[inline(always)]
            fn $fn(&mut self, rhs: Self) {
                ($trait::$fn(&mut self.0, rhs.0))
            }
        }
    )*};
}

impl_bitwise_assign_ops! {
    BitAndAssign, bitand_assign;
    BitOrAssign, bitor_assign;
    BitXorAssign, bitxor_assign;
}

impl Not for Bitboard {
    type Output = Self;

    #[inline(always)]
    fn not(self) -> Self::Output {
        Self(!self.0)
    }
}

impl Sub for Bitboard {
    type Output = Self;

    #[inline(always)]
    fn sub(self, rhs: Self) -> Self::Output {
        self & !rhs
    }
}

impl SubAssign for Bitboard {
    #[inline(always)]
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

pub struct BitboardIterator(u64);
impl Iterator for BitboardIterator {
    type Item = Square;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 0 {
            return None;
        }
        let square = self.0.trailing_zeros() as u8;
        self.0 &= self.0 - 1;

        Some(unsafe { std::mem::transmute(square) })
    }
}

impl ExactSizeIterator for BitboardIterator {
    #[inline(always)]
    fn len(&self) -> usize {
        self.0.count_ones() as usize
    }
}

impl FusedIterator for BitboardIterator {}

impl IntoIterator for Bitboard {
    type Item = Square;
    type IntoIter = BitboardIterator;

    fn into_iter(self) -> Self::IntoIter {
        BitboardIterator(self.0)
    }
}

impl fmt::Display for Bitboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const OCCUPIED_STR: &str = "X ";
        const UNOCCUPIED_STR: &str = ". ";

        for bit_idx in 0..64 {
            // Newline every 8 bits
            if bit_idx % 8 == 0 && bit_idx != 0 {
                writeln!(f)?;
            }

            // Print bit
            let bit = (self.0 >> bit_idx) & 1;
            f.write_str(if bit == 1 {
                OCCUPIED_STR
            } else {
                UNOCCUPIED_STR
            })?;
        }

        Ok(())
    }
}

impl Bitboard {
    /// An empty [Bitboard].
    pub const EMPTY: Self = Self(0);

    /// A full [Bitboard].
    pub const FULL: Self = Self(!0);

    /// A [Bitboard] containing all light squares.
    pub const LIGHT_SQUARES: Self = bitboard!(
        X . X . X . X .
        . X . X . X . X
        X . X . X . X .
        . X . X . X . X
        X . X . X . X .
        . X . X . X . X
        X . X . X . X .
        . X . X . X . X
    );

    /// A [Bitboard] containing all dark squares.
    pub const DARK_SQUARES: Self = bitboard!(
        . X . X . X . X
        X . X . X . X .
        . X . X . X . X
        X . X . X . X .
        . X . X . X . X
        X . X . X . X .
        . X . X . X . X
        X . X . X . X .
    );

    /// A [Bitboard] containing all squares on the edge.
    pub const EDGES: Self = bitboard!(
        X X X X X X X X
        X . . . . . . X
        X . . . . . . X
        X . . . . . . X
        X . . . . . . X
        X . . . . . . X
        X . . . . . . X
        X X X X X X X X
    );

    /// A [Bitboard] containing the A and H files.
    pub const EDGES_FILES: Self = bitboard!(
        X . . . . . . X
        X . . . . . . X
        X . . . . . . X
        X . . . . . . X
        X . . . . . . X
        X . . . . . . X
        X . . . . . . X
        X . . . . . . X
    );

    /// A [Bitboard] containing the First and Eighth ranks.
    pub const EDGES_RANKS: Self = bitboard!(
        X X X X X X X X
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        X X X X X X X X
    );

    /// Checks whether the [Bitboard] is empty.
    ///
    /// # Examples
    ///
    /// ```
    /// # use milo_core::Bitboard;
    /// let bb = Bitboard::EMPTY;
    /// assert!(bb.is_empty());
    /// ```
    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.0 == 0
    }

    /// Checks whether the [Bitboard] is full.
    ///
    /// # Examples
    ///
    /// ```
    /// # use milo_core::Bitboard;
    /// let bb = Bitboard::FULL;
    /// assert!(bb.is_full());
    /// ```
    #[inline(always)]
    pub const fn is_full(&self) -> bool {
        self.0 == !0
    }

    /// Get whether a square is on a Bitboard.
    #[inline(always)]
    pub const fn has(&self, sq: Square) -> bool {
        self.0 & sq.bitboard().0 != 0
    }

    /// Get the first square without checking if empty
    /// 
    /// If empty, defaults to H1
    #[inline(always)]
    pub const fn first_square_unchecked(&self) -> Square {
        unsafe { std::mem::transmute(self.0.trailing_zeros() as u8) }
    }

    /// Get the first square (in big endian order)
    #[inline(always)]
    pub const fn first_square(&self) -> Option<Square> {
        if self.is_empty() {
            return None;
        }

        Some(self.first_square_unchecked())
    }

    /// Get the amount of squares.
    #[inline(always)]
    pub const fn len(&self) -> u32 {
        self.0.count_ones()
    }
}


