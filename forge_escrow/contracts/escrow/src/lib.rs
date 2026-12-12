#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype,
    panic_with_error, token, Address, Env,
};

#[contract]
pub struct EscrowContract;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EscrowStatus {
    Funded,
    Released,
    Refunded,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Escrow {
    pub id: u64,
    pub client: Address,
    pub freelancer: Address,
    pub amount: i128,
    pub status: EscrowStatus,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Initialized,
    Admin,
    Token,
    Escrow(u64),
}

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EscrowError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    InvalidAmount = 3,
    InvalidParticipants = 4,
    EscrowAlreadyExists = 5,
    EscrowNotFound = 6,
    EscrowNotFunded = 7,
    InvalidId = 8,
}

#[contractimpl]
impl EscrowContract {
    /// Initialize the contract with a fixed SAC token address.
    pub fn initialize(
        env: Env,
        admin: Address,
        token_address: Address,
    ) {
        if env.storage().instance().has(&DataKey::Initialized) {
            panic_with_error!(&env, EscrowError::AlreadyInitialized);
        }

        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::Token, &token_address);
        env.storage()
            .instance()
            .set(&DataKey::Initialized, &true);
    }

    /// Create an escrow and transfer native Pi from the client
    /// into this contract through the configured SAC.
    pub fn create_escrow(
        env: Env,
        id: u64,
        client: Address,
        freelancer: Address,
        amount: i128,
    ) {
        Self::require_initialized(&env);

        if id == 0 {
            panic_with_error!(&env, EscrowError::InvalidId);
        }

        if amount <= 0 {
            panic_with_error!(&env, EscrowError::InvalidAmount);
        }

        if client == freelancer {
            panic_with_error!(&env, EscrowError::InvalidParticipants);
        }

        let key = DataKey::Escrow(id);

        if env.storage().persistent().has(&key) {
            panic_with_error!(&env, EscrowError::EscrowAlreadyExists);
        }

        client.require_auth();

        let token_address: Address =
            env.storage().instance().get(&DataKey::Token).unwrap();

        let contract_address = env.current_contract_address();
        let token_client = token::Client::new(&env, &token_address);

        // Transfer Pi from client to this escrow contract.
        token_client.transfer(
            &client,
            &contract_address,
            &amount,
        );

        let escrow = Escrow {
            id,
            client,
            freelancer,
            amount,
            status: EscrowStatus::Funded,
        };

        env.storage().persistent().set(&key, &escrow);
    }

    /// Release the escrowed Pi to the freelancer.
    /// Only the client can authorize this action.
    pub fn release(env: Env, id: u64) {
        Self::require_initialized(&env);

        let key = DataKey::Escrow(id);

        let mut escrow: Escrow = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or_else(|| {
                panic_with_error!(&env, EscrowError::EscrowNotFound)
            });

        if escrow.status != EscrowStatus::Funded {
            panic_with_error!(&env, EscrowError::EscrowNotFunded);
        }

        escrow.client.require_auth();

        let token_address: Address =
            env.storage().instance().get(&DataKey::Token).unwrap();

        let contract_address = env.current_contract_address();
        let token_client = token::Client::new(&env, &token_address);

        token_client.transfer(
            &contract_address,
            &escrow.freelancer,
            &escrow.amount,
        );

        escrow.status = EscrowStatus::Released;
        env.storage().persistent().set(&key, &escrow);
    }

    /// Refund the escrowed Pi to the client.
    /// Only the client can authorize this action.
    pub fn refund(env: Env, id: u64) {
        Self::require_initialized(&env);

        let key = DataKey::Escrow(id);

        let mut escrow: Escrow = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or_else(|| {
                panic_with_error!(&env, EscrowError::EscrowNotFound)
            });

        if escrow.status != EscrowStatus::Funded {
            panic_with_error!(&env, EscrowError::EscrowNotFunded);
        }

        escrow.client.require_auth();

        let token_address: Address =
            env.storage().instance().get(&DataKey::Token).unwrap();

        let contract_address = env.current_contract_address();
        let token_client = token::Client::new(&env, &token_address);

        token_client.transfer(
            &contract_address,
            &escrow.client,
            &escrow.amount,
        );

        escrow.status = EscrowStatus::Refunded;
        env.storage().persistent().set(&key, &escrow);
    }

    /// Read escrow details.
    pub fn get_escrow(env: Env, id: u64) -> Option<Escrow> {
        env.storage()
            .persistent()
            .get(&DataKey::Escrow(id))
    }

    /// Return the configured SAC address.
    pub fn get_token(env: Env) -> Address {
        Self::require_initialized(&env);

        env.storage()
            .instance()
            .get(&DataKey::Token)
            .unwrap()
    }

    fn require_initialized(env: &Env) {
        if !env.storage().instance().has(&DataKey::Initialized) {
            panic_with_error!(env, EscrowError::NotInitialized);
        }
    }
}

#[cfg(test)]
#[cfg(test)]
mod test;
