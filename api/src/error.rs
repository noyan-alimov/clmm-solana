use steel::*;

#[derive(Debug, Error, Clone, Copy, PartialEq, Eq, IntoPrimitive)]
#[repr(u32)]
pub enum ClmmError {
    #[error("Max number u64 value exceeded")]
    MaxNumExceeds = 0,
    #[error("Invalid account")]
    InvalidAccount = 1,
    #[error("Token max amount exceeded")]
    TokenMaxAmountExceeded = 2,
    #[error("No next initialized tick found")]
    NoNextInitializedTick = 3,
    #[error("Insufficient output amount")]
    InsufficientOutputAmount = 4,
    #[error("Swap amount too small to proceed")]
    SwapAmountTooSmall = 5,
}

error!(ClmmError);
