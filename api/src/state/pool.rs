use steel::*;

use super::ClmmAccount;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Pool {
    pub tick_spacing: u64,
    pub fee_rate: u64,
    pub protocol_fee_rate: u64,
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
    pub ticks: ArrayMap,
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
}

account!(ClmmAccount, Pool);

pub const LOWEST_TICK_INDEX: i64 = -49999;
pub const HIGHEST_TICK_INDEX: i64 = 50000;
const MAX_TICKS: usize = 100_000;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct Tick {
    pub initialized: u64, // 0 for false, 1 for true
    pub liquidity_net: i64,
    pub liquidity_gross: u64,
    pub fee_growth_outside_a: u64, // Q64.64
    pub fee_growth_outside_b: u64, // Q64.64
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct MapEntry {
    pub key: i64,
    pub value: Tick,
}

impl MapEntry {
    pub const fn new(key: i64, value: Tick) -> Self {
        Self { key, value }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrayMap {
    data: [MapEntry; MAX_TICKS],
    len: u64,
}

unsafe impl Pod for ArrayMap {}
unsafe impl Zeroable for ArrayMap {}

impl ArrayMap {
    pub const fn new() -> Self {
        Self {
            data: [MapEntry {
                key: 0,
                value: Tick {
                    initialized: 0,
                    liquidity_net: 0,
                    liquidity_gross: 0,
                    fee_growth_outside_a: 0,
                    fee_growth_outside_b: 0,
                },
            }; MAX_TICKS],
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn is_full(&self) -> bool {
        self.len as usize == MAX_TICKS
    }

    pub fn contains_key(&self, key: &i64) -> bool {
        self.binary_search_key(&key).is_ok()
    }

    pub fn get(&self, key: &i64) -> Option<Tick> {
        self.binary_search_key(key)
            .ok()
            .map(|pos| self.data[pos].value)
    }

    pub fn insert(&mut self, key: i64, tick: Tick) -> bool {
        if self.is_full() {
            return false;
        }

        match self.binary_search_key(&key) {
            Ok(pos) => {
                self.data[pos].value = tick;
                true
            }
            Err(pos) => {
                for i in (pos..self.len()).rev() {
                    self.data[i + 1] = self.data[i];
                }
                self.data[pos] = MapEntry::new(key, tick);
                self.len += 1;
                true
            }
        }
    }

    pub fn remove(&mut self, key: &i64) -> bool {
        match self.binary_search_key(key) {
            Ok(pos) => {
                for i in pos..(self.len() - 1) {
                    self.data[i] = self.data[i + 1];
                }
                self.data[self.len() - 1] = MapEntry {
                    key: 0,
                    value: Tick {
                        initialized: 0,
                        liquidity_net: 0,
                        liquidity_gross: 0,
                        fee_growth_outside_a: 0,
                        fee_growth_outside_b: 0,
                    },
                };
                self.len -= 1;
                true
            }
            Err(_) => false,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &MapEntry> {
        self.data[..self.len()].iter()
    }

    pub fn keys(&self) -> impl Iterator<Item = &i64> {
        self.iter().map(|entry| &entry.key)
    }

    pub fn values(&self) -> impl Iterator<Item = &Tick> + '_ {
        self.iter().map(|entry| &entry.value)
    }

    fn binary_search_key(&self, key: &i64) -> Result<usize, usize> {
        self.data[..self.len()].binary_search_by(|entry| entry.key.cmp(key))
    }
}
