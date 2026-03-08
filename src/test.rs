#![cfg(test)]
extern crate std;

use super::{SubscriptionContract, SubscriptionContractClient, SubscriptionDef};
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn test_initialize_and_create_def() {
    let env = Env::default();
    let contract_id = env.register_contract(None, SubscriptionContract);
    let client = SubscriptionContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let token = Address::generate(&env);

    client.initialize(&admin, &token);

    env.mock_all_auths();

    let plan_id = 1;
    let amount = 10_000_000;
    let interval = 2_592_000; // 30 days in seconds

    client.create_subscription_def(&plan_id, &amount, &interval);

    let auths = env.auths();
    assert_eq!(auths.len(), 1);
    assert_eq!(auths[0].0, admin); // Admin authorized the action

    let stored_def = client.get_subscription_def(&plan_id).unwrap();
    assert_eq!(
        stored_def,
        SubscriptionDef {
            amount,
            interval,
        }
    );
}
