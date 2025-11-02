mod pool;
mod position;

pub use pool::*;
pub use position::*;

use steel::*;

use crate::consts::*;

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, IntoPrimitive, TryFromPrimitive)]
pub enum ClmmAccount {
    Pool = 0,
    Position = 1,
}

pub fn pool_pda(mint_a: Pubkey, mint_b: Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[POOL, mint_a.as_ref(), mint_b.as_ref()], &crate::id())
}

pub fn position_pda(pool: Pubkey, owner: Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[POSITION, pool.as_ref(), owner.as_ref()], &crate::id())
}

pub fn vault_pda(pool: Pubkey, mint: Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[VAULT, pool.as_ref(), mint.as_ref()], &crate::id())
}
