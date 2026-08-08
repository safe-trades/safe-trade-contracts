#![no_std]

mod types;

#[cfg(test)]
mod test;

use soroban_sdk::{contract, contractimpl, token::TokenClient, Address, Env, Symbol};
use types::{
    DataKey, Error, Escrow, EscrowCreated, EscrowState, EscrowStateChanged, FEE_BPS_DENOMINATOR,
};

fn ensure_initialized(env: &Env) -> Result<(), Error> {
    if !env.storage().instance().has(&DataKey::Admin) {
        return Err(Error::NotInitialized);
    }
    Ok(())
}

fn read_admin(env: &Env) -> Result<Address, Error> {
    ensure_initialized(env)?;
    env.storage()
        .instance()
        .get(&DataKey::Admin)
        .ok_or(Error::NotInitialized)
}

fn read_fee_bps(env: &Env) -> Result<u32, Error> {
    ensure_initialized(env)?;
    env.storage()
        .instance()
        .get(&DataKey::FeeBps)
        .ok_or(Error::NotInitialized)
}

fn read_escrow(env: &Env, id: &u32) -> Result<Escrow, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Escrow(*id))
        .ok_or(Error::EscrowNotFound)
}

fn write_escrow(env: &Env, id: &u32, escrow: &Escrow) {
    env.storage()
        .persistent()
        .set(&DataKey::Escrow(*id), escrow);
}

fn require_state(escrow: &Escrow, expected: EscrowState) -> Result<(), Error> {
    if escrow.state != expected {
        return Err(Error::InvalidState);
    }
    Ok(())
}

fn compute_fee(amount: i128, fee_bps: u32) -> i128 {
    amount * i128::from(fee_bps) / i128::from(FEE_BPS_DENOMINATOR)
}

fn release(env: &Env, escrow: &Escrow) -> Result<(), Error> {
    let fee_bps = read_fee_bps(env)?;
    let fee = compute_fee(escrow.amount, fee_bps);
    let payout = escrow.amount - fee;

    let contract = env.current_contract_address();
    let client = TokenClient::new(env, &escrow.token);

    if payout > 0 {
        client.transfer(&contract, &escrow.seller, &payout);
    }
    if fee > 0 {
        let admin = read_admin(env)?;
        client.transfer(&contract, &admin, &fee);
    }
    Ok(())
}

#[contract]
pub struct SafeTradeEscrow;

#[contractimpl]
impl SafeTradeEscrow {
    pub fn initialize(env: Env, admin: Address, fee_bps: u32) -> Result<(), Error> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(Error::AlreadyInitialized);
        }
        if fee_bps > FEE_BPS_DENOMINATOR {
            return Err(Error::InvalidFee);
        }
        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::FeeBps, &fee_bps);
        env.storage().instance().set(&DataKey::Counter, &0u32);
        Ok(())
    }

    pub fn admin(env: Env) -> Result<Address, Error> {
        read_admin(&env)
    }

    pub fn fee_bps(env: Env) -> Result<u32, Error> {
        read_fee_bps(&env)
    }

    pub fn create_escrow(
        env: Env,
        buyer: Address,
        seller: Address,
        token: Address,
        amount: i128,
        reference: Symbol,
    ) -> Result<u32, Error> {
        ensure_initialized(&env)?;
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        buyer.require_auth();

        let counter: u32 = env.storage().instance().get(&DataKey::Counter).unwrap_or(0);
        let id = counter.checked_add(1).ok_or(Error::InvalidAmount)?;
        env.storage().instance().set(&DataKey::Counter, &id);

        let now = env.ledger().timestamp();
        let escrow = Escrow {
            id,
            buyer: buyer.clone(),
            seller: seller.clone(),
            token: token.clone(),
            amount,
            reference,
            state: EscrowState::Created,
            created: now,
            updated: now,
        };
        env.storage()
            .persistent()
            .set(&DataKey::Escrow(id), &escrow);

        EscrowCreated {
            id,
            buyer,
            seller,
            token,
            amount,
        }
        .publish(&env);

        Ok(id)
    }

    pub fn escrow(env: Env, id: u32) -> Result<Escrow, Error> {
        read_escrow(&env, &id)
    }

    pub fn fund(env: Env, id: u32) -> Result<(), Error> {
        let mut escrow = read_escrow(&env, &id)?;
        escrow.buyer.require_auth();
        require_state(&escrow, EscrowState::Created)?;

        let contract = env.current_contract_address();
        let client = TokenClient::new(&env, &escrow.token);
        client.transfer(&escrow.buyer, &contract, &escrow.amount);

        escrow.state = EscrowState::Funded;
        escrow.updated = env.ledger().timestamp();
        write_escrow(&env, &id, &escrow);

        EscrowStateChanged {
            id,
            from: EscrowState::Created,
            to: EscrowState::Funded,
        }
        .publish(&env);
        Ok(())
    }

    pub fn ship(env: Env, id: u32) -> Result<(), Error> {
        let mut escrow = read_escrow(&env, &id)?;
        escrow.seller.require_auth();
        require_state(&escrow, EscrowState::Funded)?;

        escrow.state = EscrowState::Shipped;
        escrow.updated = env.ledger().timestamp();
        write_escrow(&env, &id, &escrow);

        EscrowStateChanged {
            id,
            from: EscrowState::Funded,
            to: EscrowState::Shipped,
        }
        .publish(&env);
        Ok(())
    }

    pub fn confirm(env: Env, id: u32) -> Result<(), Error> {
        let mut escrow = read_escrow(&env, &id)?;
        escrow.buyer.require_auth();
        require_state(&escrow, EscrowState::Shipped)?;

        release(&env, &escrow)?;

        escrow.state = EscrowState::Released;
        escrow.updated = env.ledger().timestamp();
        write_escrow(&env, &id, &escrow);

        EscrowStateChanged {
            id,
            from: EscrowState::Shipped,
            to: EscrowState::Released,
        }
        .publish(&env);
        Ok(())
    }

    pub fn dispute(env: Env, id: u32) -> Result<(), Error> {
        let mut escrow = read_escrow(&env, &id)?;
        escrow.buyer.require_auth();
        if escrow.state != EscrowState::Funded && escrow.state != EscrowState::Shipped {
            return Err(Error::InvalidState);
        }
        let from = escrow.state;

        escrow.state = EscrowState::Disputed;
        escrow.updated = env.ledger().timestamp();
        write_escrow(&env, &id, &escrow);

        EscrowStateChanged {
            id,
            from,
            to: EscrowState::Disputed,
        }
        .publish(&env);
        Ok(())
    }

    pub fn resolve_dispute(env: Env, id: u32, refund_buyer: bool) -> Result<(), Error> {
        let mut escrow = read_escrow(&env, &id)?;
        read_admin(&env)?.require_auth();
        require_state(&escrow, EscrowState::Disputed)?;

        if refund_buyer {
            let contract = env.current_contract_address();
            let client = TokenClient::new(&env, &escrow.token);
            client.transfer(&contract, &escrow.buyer, &escrow.amount);
            escrow.state = EscrowState::Refunded;
        } else {
            release(&env, &escrow)?;
            escrow.state = EscrowState::Released;
        }
        escrow.updated = env.ledger().timestamp();
        write_escrow(&env, &id, &escrow);

        EscrowStateChanged {
            id,
            from: EscrowState::Disputed,
            to: escrow.state,
        }
        .publish(&env);
        Ok(())
    }

    pub fn refund(env: Env, id: u32) -> Result<(), Error> {
        let mut escrow = read_escrow(&env, &id)?;
        escrow.buyer.require_auth();
        if escrow.state != EscrowState::Created && escrow.state != EscrowState::Funded {
            return Err(Error::InvalidState);
        }
        let from = escrow.state;

        if escrow.state == EscrowState::Funded {
            let contract = env.current_contract_address();
            let client = TokenClient::new(&env, &escrow.token);
            client.transfer(&contract, &escrow.buyer, &escrow.amount);
        }

        escrow.state = EscrowState::Refunded;
        escrow.updated = env.ledger().timestamp();
        write_escrow(&env, &id, &escrow);

        EscrowStateChanged {
            id,
            from,
            to: EscrowState::Refunded,
        }
        .publish(&env);
        Ok(())
    }
}
