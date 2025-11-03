use steel::*;
use std::fmt;

use super::ClmmAccount;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct Position {
    pub liquidity: u64,
    pub tick_lower_index: i64,
    pub tick_upper_index: i64,
    pub fee_growth_checkpoint_a: u64, // Q64.64
    pub fee_growth_checkpoint_b: u64, // Q64.64
    pub fee_owed_a: u64,
    pub fee_owed_b: u64,
}

impl fmt::Debug for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Position {{")?;
        writeln!(f, "    liquidity: {},", self.liquidity)?;
        writeln!(f, "    tick_lower_index: {},", self.tick_lower_index)?;
        writeln!(f, "    tick_upper_index: {},", self.tick_upper_index)?;
        writeln!(f, "    fee_growth_checkpoint_a: {},", self.fee_growth_checkpoint_a)?;
        writeln!(f, "    fee_growth_checkpoint_b: {},", self.fee_growth_checkpoint_b)?;
        writeln!(f, "    fee_owed_a: {},", self.fee_owed_a)?;
        write!(f, "    fee_owed_b: {}", self.fee_owed_b)?;
        write!(f, "\n}}")
    }
}

account!(ClmmAccount, Position);
