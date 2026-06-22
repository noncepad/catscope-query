use solana_sdk::pubkey::Pubkey;

#[cfg(feature = "async")]
pub mod addr;
pub mod common;
#[cfg(feature = "async")]
pub mod edge;
#[cfg(feature = "async")]
pub mod hook;
pub mod kamino;
pub mod orca;
pub mod raydium;
pub mod safejar;
pub mod sanctum;
pub mod solpipe;
#[cfg(feature = "async")]
pub mod zerohop;
#[cfg(feature = "async")]
pub mod proto {
    pub mod catscope {
        tonic::include_proto!("catscopestate");
    }
    pub mod echo {
        tonic::include_proto!("testecho");
    }
}
pub use kamino::KAMINO_LENDING_PROGRAM_ID;
pub use orca::ORCA_WHIRLPOOL_PROGRAM_ID;
pub use raydium::amm::RAYDIUM_AMM_PROGRAM_ID;
pub use raydium::clmm::RAYDIUM_CLMM_PROGRAM_ID;
pub use raydium::cpmm::RAYDIUM_CPMM_PROGRAM_ID;
pub use sanctum::S_CONTROLLER_PROGRAM_ID;
pub const PROGRAM_SAFEJAR: Pubkey =
    Pubkey::from_str_const("jarMRc5v8QZLn8AawsmwN426mG9HHVaAtiZwa7rMi9J");
pub const PROGRAM_SOLPIPE: Pubkey =
    Pubkey::from_str_const("CBAidZ5BjA1BYi9WF6Ca1AaWakF2MPxkVgp7oo5tDyW3");
pub const PROGRAM_SOLPIPE_UTIL: Pubkey =
    Pubkey::from_str_const("UtiLqmX44jSpw5CD4YR36CEqgMCyfM1EouqbXuGSHjh");
