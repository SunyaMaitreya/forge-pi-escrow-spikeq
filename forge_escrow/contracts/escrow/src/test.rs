use super::*;
use soroban_sdk::{
    testutils::Address as _,
    token,
    Address,
    Env,
};

fn setup() -> (
    Env,
    EscrowContractClient<'static>,
    Address,
    Address,
    Address,
    Address,
) {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let client = Address::generate(&env);
    let freelancer = Address::generate(&env);

    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token_address = sac.address();

    let asset_admin =
        token::StellarAssetClient::new(&env, &token_address);

    asset_admin.mint(&client, &1_000);

    let contract_id = env.register(EscrowContract, ());
    let contract = EscrowContractClient::new(&env, &contract_id);

    contract.initialize(&admin, &token_address);

    (
        env,
        contract,
        client,
        freelancer,
        token_address,
        contract_id,
    )
}

#[test]
fn test_create_escrow_locks_tokens() {
    let (
        env,
        contract,
        client,
        freelancer,
        token_address,
        contract_id,
    ) = setup();

    contract.create_escrow(&1, &client, &freelancer, &100);

    let token_client =
        token::Client::new(&env, &token_address);

    assert_eq!(token_client.balance(&client), 900);
    assert_eq!(token_client.balance(&contract_id), 100);

    let escrow = contract.get_escrow(&1).unwrap();

    assert_eq!(escrow.amount, 100);
    assert_eq!(escrow.status, EscrowStatus::Funded);
}

#[test]
fn test_release_transfers_tokens_to_freelancer() {
    let (
        env,
        contract,
        client,
        freelancer,
        token_address,
        contract_id,
    ) = setup();

    contract.create_escrow(&1, &client, &freelancer, &100);
    contract.release(&1);

    let token_client =
        token::Client::new(&env, &token_address);

    assert_eq!(token_client.balance(&contract_id), 0);
    assert_eq!(token_client.balance(&freelancer), 100);

    let escrow = contract.get_escrow(&1).unwrap();

    assert_eq!(escrow.status, EscrowStatus::Released);
}

#[test]
fn test_refund_returns_tokens_to_client() {
    let (
        env,
        contract,
        client,
        freelancer,
        token_address,
        contract_id,
    ) = setup();

    contract.create_escrow(&1, &client, &freelancer, &100);
    contract.refund(&1);

    let token_client =
        token::Client::new(&env, &token_address);

    assert_eq!(token_client.balance(&contract_id), 0);
    assert_eq!(token_client.balance(&client), 1_000);

    let escrow = contract.get_escrow(&1).unwrap();

    assert_eq!(escrow.status, EscrowStatus::Refunded);
}

#[test]
#[should_panic]
fn test_cannot_create_duplicate_escrow() {
    let (_, contract, client, freelancer, _, _) = setup();

    contract.create_escrow(&1, &client, &freelancer, &100);
    contract.create_escrow(&1, &client, &freelancer, &100);
}

#[test]
#[should_panic]
fn test_cannot_release_twice() {
    let (_, contract, client, freelancer, _, _) = setup();

    contract.create_escrow(&1, &client, &freelancer, &100);
    contract.release(&1);
    contract.release(&1);
}

#[test]
#[should_panic]
fn test_cannot_refund_twice() {
    let (_, contract, client, freelancer, _, _) = setup();

    contract.create_escrow(&1, &client, &freelancer, &100);
    contract.refund(&1);
    contract.refund(&1);
}
