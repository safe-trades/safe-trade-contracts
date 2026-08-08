use soroban_sdk::{contracterror, contractevent, contracttype, Address, Symbol};

pub const FEE_BPS_DENOMINATOR: u32 = 10_000;

#[contracttype]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EscrowState {
    Created,
    Funded,
    Shipped,
    Released,
    Disputed,
    Refunded,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Escrow {
    pub id: u32,
    pub buyer: Address,
    pub seller: Address,
    pub token: Address,
    pub amount: i128,
    pub reference: Symbol,
    pub state: EscrowState,
    pub created: u64,
    pub updated: u64,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataKey {
    Admin,
    FeeBps,
    Counter,
    Escrow(u32),
}

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Error {
    NotInitialized = 1,
    AlreadyInitialized = 2,
    NotAuthorized = 3,
    EscrowNotFound = 4,
    InvalidState = 5,
    InvalidAmount = 6,
    InvalidFee = 7,
}

#[contractevent]
#[derive(Clone, Debug)]
pub struct EscrowCreated {
    pub id: u32,
    pub buyer: Address,
    pub seller: Address,
    pub token: Address,
    pub amount: i128,
}

#[contractevent]
#[derive(Clone, Debug)]
pub struct EscrowStateChanged {
    pub id: u32,
    pub from: EscrowState,
    pub to: EscrowState,
}
