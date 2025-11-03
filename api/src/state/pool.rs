use std::fmt;
use steel::*;

use super::ClmmAccount;

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
pub struct Pool {
    pub tick_spacing: u64,
    pub fee_rate: u64,          // 10000 = 100%
    pub protocol_fee_rate: u64, // 10000 = 100%
    pub liquidity: u64,
    pub sqrt_price: u64, // Q64.64
    pub tick_current_index: i64,
    pub token_mint_a: Pubkey,
    pub token_mint_b: Pubkey,
    pub token_vault_a: Pubkey,
    pub token_vault_b: Pubkey,
    pub fee_growth_global_a: u64, // Q64.64
    pub fee_growth_global_b: u64, // Q64.64
    pub protocol_fee_owed_a: u64,
    pub protocol_fee_owed_b: u64,
    pub ticks: [Tick; MAX_TICKS],
}

unsafe impl Pod for Pool {}
unsafe impl Zeroable for Pool {}

impl fmt::Debug for Pool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Pool {{")?;
        writeln!(f, "    tick_spacing: {},", self.tick_spacing)?;
        writeln!(f, "    fee_rate: {},", self.fee_rate)?;
        writeln!(f, "    protocol_fee_rate: {},", self.protocol_fee_rate)?;
        writeln!(f, "    liquidity: {},", self.liquidity)?;
        writeln!(f, "    sqrt_price: {},", self.sqrt_price)?;
        writeln!(f, "    tick_current_index: {},", self.tick_current_index)?;
        writeln!(f, "    token_mint_a: {},", self.token_mint_a)?;
        writeln!(f, "    token_mint_b: {},", self.token_mint_b)?;
        writeln!(f, "    token_vault_a: {},", self.token_vault_a)?;
        writeln!(f, "    token_vault_b: {},", self.token_vault_b)?;
        writeln!(f, "    fee_growth_global_a: {},", self.fee_growth_global_a)?;
        writeln!(f, "    fee_growth_global_b: {},", self.fee_growth_global_b)?;
        writeln!(f, "    protocol_fee_owed_a: {},", self.protocol_fee_owed_a)?;
        writeln!(f, "    protocol_fee_owed_b: {},", self.protocol_fee_owed_b)?;
        writeln!(f, "    ticks: [")?;
        
        for (i, tick) in self.ticks.iter().enumerate() {
            if tick.initialized != 0 {
                let tick_index = LOWEST_TICK_INDEX + i as i64;
                writeln!(f, "        Tick {}: {{ initialized: {}, liquidity_net: {}, liquidity_gross: {}, fee_growth_outside_a: {}, fee_growth_outside_b: {} }}", 
                    tick_index, tick.initialized, tick.liquidity_net, tick.liquidity_gross,
                    tick.fee_growth_outside_a, tick.fee_growth_outside_b)?;
            }
        }
        
        writeln!(f, "    ]")?;
        write!(f, "}}")
    }
}

impl Pool {
    pub fn check_tick_index_is_within_bounds_and_adheres_to_tick_spacing(
        &self,
        tick_index: i64,
    ) -> bool {
        self.check_tick_index_is_within_bounds(tick_index)
            && self.check_tick_index_adheres_to_tick_spacing(tick_index)
    }

    fn check_tick_index_is_within_bounds(&self, tick_index: i64) -> bool {
        tick_index >= LOWEST_TICK_INDEX && tick_index <= HIGHEST_TICK_INDEX
    }

    fn check_tick_index_adheres_to_tick_spacing(&self, tick_index: i64) -> bool {
        tick_index % self.tick_spacing as i64 == 0
    }

    pub fn get_tick(&self, index: i64) -> Tick {
        let offset = self.index_to_offset(index);
        self.ticks[offset]
    }

    pub fn set_tick(&mut self, index: i64, tick: Tick) -> bool {
        let offset = self.index_to_offset(index);
        self.ticks[offset] = tick;
        true
    }

    pub fn index_to_offset(&self, index: i64) -> usize {
        (index - LOWEST_TICK_INDEX) as usize
    }
}

account!(ClmmAccount, Pool);

pub const LOWEST_TICK_INDEX: i64 = -17512;
pub const HIGHEST_TICK_INDEX: i64 = -17313;
pub const MAX_TICKS: usize = 200;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Tick {
    pub initialized: u64, // 0 for false, 1 for true
    pub liquidity_net: i64,
    pub liquidity_gross: u64,
    pub fee_growth_outside_a: u64, // Q64.64
    pub fee_growth_outside_b: u64, // Q64.64
}
