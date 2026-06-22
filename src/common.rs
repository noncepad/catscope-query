use solana_sdk::pubkey::Pubkey;

// SAFETY: Pubkey is #[repr(transparent)] over [u8; 32] with alignment 1.
#[inline]
pub fn read_pk(data: &[u8], off: usize) -> &Pubkey {
    let bytes: &[u8; 32] = data[off..off + 32].try_into().unwrap();
    unsafe { &*(bytes as *const [u8; 32] as *const Pubkey) }
}
