use steel::*;

#[derive(Debug, Error, Clone, Copy, PartialEq, Eq, IntoPrimitive)]
#[repr(u32)]
pub enum ClmmError {
    #[error("Max number u64 value exceeded")]
    MaxNumExceeds = 0,
}

error!(ClmmError);
