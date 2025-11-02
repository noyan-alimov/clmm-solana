use steel::*;

use super::ClmmAccount;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Position {
    pub liquidity: u64,
    pub tick_lower_index: u64,
    pub tick_upper_index: u64,
    pub fee_growth_checkpoint_a: u64, // Q64.64
    pub fee_growth_checkpoint_b: u64, // Q64.64
    pub fee_owed_a: u64,
    pub fee_owed_b: u64,
}

account!(ClmmAccount, Position);
