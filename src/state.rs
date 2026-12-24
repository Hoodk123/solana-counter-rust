use solana_program::{program_error::ProgramError, pubkey::Pubkey};

/// What the program remembers between calls.
///
/// Solana stores plain bytes, so we choose where each field goes:
///
/// | bytes    | meaning                       |
/// |----------|-------------------------------|
/// | 0        | 1 once the counter is created |
/// | 1 to 32  | the owner's public key        |
/// | 33 to 40 | the count (little-endian u64) |
#[derive(Debug, PartialEq, Eq)]
pub struct Counter {
    pub owner: Pubkey,
    pub count: u64,
}

impl Counter {
    /// Size of a counter account in bytes.
    pub const SIZE: usize = 1 + 32 + 8;

    pub fn is_initialized(data: &[u8]) -> Result<bool, ProgramError> {
        if data.len() != Self::SIZE {
            return Err(ProgramError::InvalidAccountData);
        }
        Ok(data[0] != 0)
    }

    /// Read a counter out of an account's bytes.
    pub fn load(data: &[u8]) -> Result<Self, ProgramError> {
        if !Self::is_initialized(data)? {
            return Err(ProgramError::UninitializedAccount);
        }

        let mut owner = [0; 32];
        owner.copy_from_slice(&data[1..33]);
        let mut count = [0; 8];
        count.copy_from_slice(&data[33..41]);

        Ok(Self {
            owner: Pubkey::new_from_array(owner),
            count: u64::from_le_bytes(count),
        })
    }

    /// Write this counter into an account's bytes.
    pub fn save(&self, data: &mut [u8]) -> Result<(), ProgramError> {
        if data.len() != Self::SIZE {
            return Err(ProgramError::InvalidAccountData);
        }
        data[0] = 1;
        data[1..33].copy_from_slice(self.owner.as_ref());
        data[33..41].copy_from_slice(&self.count.to_le_bytes());
        Ok(())
    }
}
