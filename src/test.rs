use soroban_sdk::{
    symbol_short,
    testutils::Address as _,
    token::{StellarAssetClient, TokenClient},
    Address, Env, Symbol,
};

use crate::{Error, EscrowState, SafeTradeEscrow, SafeTradeEscrowClient};

const REF: Symbol = symbol_short!("ORD001");

struct Setup {
    env: Env,
    contract_id: Address,
    admin: Address,
    buyer: Address,
    seller: Address,
    token: Address,
}

impl Setup {
    fn client(&self) -> SafeTradeEscrowClient<'_> {
        SafeTradeEscrowClient::new(&self.env, &self.contract_id)
    }
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let buyer = Address::generate(&env);
    let seller = Address::generate(&env);
    let token_admin = Address::generate(&env);

    let token = env
        .register_stellar_asset_contract_v2(token_admin)
        .address();
    let token_client = StellarAssetClient::new(&env, &token);
    token_client.mint(&buyer, &1000);
    token_client.mint(&seller, &1000);

    let contract_id = env.register(SafeTradeEscrow, ());
    let client = SafeTradeEscrowClient::new(&env, &contract_id);
    client.initialize(&admin, &250);

    Setup {
        env,
        contract_id,
        admin,
        buyer,
        seller,
        token,
    }
}

fn token_balance(env: &Env, token: &Address, who: &Address) -> i128 {
    TokenClient::new(env, token).balance(who)
}

#[test]
fn full_happy_path() {
    let s = setup();

    let id = s
        .client()
        .create_escrow(&s.buyer, &s.seller, &s.token, &500, &REF);
    assert_eq!(s.client().escrow(&id).state, EscrowState::Created);

    s.client().fund(&id);
    assert_eq!(token_balance(&s.env, &s.token, &s.buyer), 500);
    assert_eq!(token_balance(&s.env, &s.token, &s.contract_id), 500);

    s.client().ship(&id);
    assert_eq!(s.client().escrow(&id).state, EscrowState::Shipped);

    s.client().confirm(&id);
    assert_eq!(s.client().escrow(&id).state, EscrowState::Released);

    let fee = 500 * 250 / 10_000;
    assert_eq!(token_balance(&s.env, &s.token, &s.seller), 1000 + 500 - fee);
    assert_eq!(token_balance(&s.env, &s.token, &s.admin), fee);
    assert_eq!(token_balance(&s.env, &s.token, &s.contract_id), 0);
}

#[test]
fn refund_before_ship() {
    let s = setup();

    let id = s
        .client()
        .create_escrow(&s.buyer, &s.seller, &s.token, &200, &REF);
    s.client().fund(&id);
    s.client().refund(&id);

    assert_eq!(s.client().escrow(&id).state, EscrowState::Refunded);
    assert_eq!(token_balance(&s.env, &s.token, &s.buyer), 1000);
}

#[test]
fn dispute_resolved_to_refund() {
    let s = setup();

    let id = s
        .client()
        .create_escrow(&s.buyer, &s.seller, &s.token, &300, &REF);
    s.client().fund(&id);
    s.client().ship(&id);
    s.client().dispute(&id);
    assert_eq!(s.client().escrow(&id).state, EscrowState::Disputed);

    s.client().resolve_dispute(&id, &true);
    assert_eq!(s.client().escrow(&id).state, EscrowState::Refunded);
    assert_eq!(token_balance(&s.env, &s.token, &s.buyer), 1000);
}

#[test]
fn dispute_resolved_to_release() {
    let s = setup();

    let id = s
        .client()
        .create_escrow(&s.buyer, &s.seller, &s.token, &300, &REF);
    s.client().fund(&id);
    s.client().ship(&id);
    s.client().dispute(&id);

    s.client().resolve_dispute(&id, &false);
    assert_eq!(s.client().escrow(&id).state, EscrowState::Released);

    let fee = 300 * 250 / 10_000;
    assert_eq!(token_balance(&s.env, &s.token, &s.seller), 1000 + 300 - fee);
}

#[test]
fn invalid_state_transitions_fail() {
    let s = setup();

    let id = s
        .client()
        .create_escrow(&s.buyer, &s.seller, &s.token, &100, &REF);

    assert_eq!(s.client().try_ship(&id), Err(Ok(Error::InvalidState)));

    s.client().fund(&id);
    assert_eq!(s.client().try_fund(&id), Err(Ok(Error::InvalidState)));
}

#[test]
fn zero_amount_rejected() {
    let s = setup();

    assert_eq!(
        s.client()
            .try_create_escrow(&s.buyer, &s.seller, &s.token, &0, &REF),
        Err(Ok(Error::InvalidAmount))
    );
}

#[test]
fn fee_bps_bounds() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);

    let contract_id = env.register(SafeTradeEscrow, ());
    let client = SafeTradeEscrowClient::new(&env, &contract_id);

    assert_eq!(
        client.try_initialize(&admin, &10_001),
        Err(Ok(Error::InvalidFee))
    );
}

#[test]
fn initialize_only_once() {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);

    let contract_id = env.register(SafeTradeEscrow, ());
    let client = SafeTradeEscrowClient::new(&env, &contract_id);

    client.initialize(&admin, &100);
    assert_eq!(
        client.try_initialize(&admin, &100),
        Err(Ok(Error::AlreadyInitialized))
    );
}
