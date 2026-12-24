use solana_program::program_error::ProgramError;

/// Everything a user can ask this program to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    /// Log a greeting. Sent as no bytes at all.
    Hello,
    /// Create a counter at zero. Sent as the byte `0`.
    Initialize,
    /// Add one. Sent as the byte `1`.
    Increment,
    /// Take away one. Sent as the byte `2`.
    Decrement,
}

impl Instruction {
    /// Turn raw bytes from the network into an instruction, or reject them.
    pub fn from_bytes(data: &[u8]) -> Result<Self, ProgramError> {
        match data {
            [] => Ok(Self::Hello),
            [0] => Ok(Self::Initialize),
            [1] => Ok(Self::Increment),
            [2] => Ok(Self::Decrement),
            _ => Err(ProgramError::InvalidInstructionData),
        }
    }
}
