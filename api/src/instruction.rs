use steel::*;

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq, TryFromPrimitive)]
pub enum ClmmInstruction {
    InitPool = 0,
    InitPosition = 1,
    IncreaseLiquidity = 2,
    Swap = 3,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct InitPool {
    pub tick_spacing: [u8; 8],
    pub fee_rate: [u8; 8],
    pub protocol_fee_rate: [u8; 8],
    pub initial_sqrt_price: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct InitPosition {
    pub tick_lower_index: [u8; 8],
    pub tick_upper_index: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct IncreaseLiquidity {
    pub liquidity: [u8; 8],
    pub token_max_a: [u8; 8],
    pub token_max_b: [u8; 8],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Swap {
    pub input_amount: [u8; 8],
    pub min_output_amount: [u8; 8],
    pub a_to_b: [u8; 8], // 0 for false, 1 for true
}

instruction!(ClmmInstruction, InitPool);
instruction!(ClmmInstruction, InitPosition);
instruction!(ClmmInstruction, IncreaseLiquidity);
instruction!(ClmmInstruction, Swap);
