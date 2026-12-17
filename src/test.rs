#![cfg(test)]
extern crate std;

use super::{
    SubscriptionContract, SubscriptionContractClient, SubscriptionDef, SubscriptionStatus,
};
use soroban_sdk::{testutils::Address as _, Address, Env};

const NOW: u64 = 1_000_000;
const INTERVAL: u64 = 2_592_000; // 30 days in seconds
const AMOUNT: i128 = 10_000_000;

/// Registers a fresh, initialized contract together with an admin address.
fn setup(env: &Env) -> (SubscriptionContractClient, Address) {
    let contract_id = env.register_contract(None, SubscriptionContract);
    let client = SubscriptionContractClient::new(env, &contract_id);

    let admin = Address::generate(env);
    let token = Address::generate(env);
    client.initialize(&admin, &token);

    env.mock_all_auths();
    client.create_subscription_def(&1, &AMOUNT, &INTERVAL);

    (client, admin)
}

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
    assert_eq!(stored_def, SubscriptionDef { amount, interval });
}

#[test]
fn test_subscribe_and_query_status() {
    let env = Env::default();
    env.ledger().set_timestamp(NOW);
    let (client, _) = setup(&env);

    let user = Address::generate(&env);
    client.subscribe(&user, &1);

    let auths = env.auths();
    assert_eq!(auths.len(), 1);
    assert_eq!(auths[0].0, user); // Subscriber authorized the action

    let status = client.get_subscription_status(&user).unwrap();
    assert_eq!(
        status,
        SubscriptionStatus {
            plan_id: 1,
            active: true,
            start_time: NOW,
            expires_at: NOW + INTERVAL,
        }
    );
}

#[test]
fn test_unsubscribe_deactivates_subscription() {
    let env = Env::default();
    env.ledger().set_timestamp(NOW);
    let (client, _) = setup(&env);

    let user = Address::generate(&env);
    client.subscribe(&user, &1);
    client.unsubscribe(&user);

    let auths = env.auths();
    assert_eq!(auths.len(), 1);
    assert_eq!(auths[0].0, user); // Subscriber authorized the action

    let status = client.get_subscription_status(&user).unwrap();
    assert!(!status.active);
    // The rest of the cycle is still visible for querying.
    assert_eq!(status.expires_at, NOW + INTERVAL);
}

#[test]
fn test_get_status_of_unknown_user_is_none() {
    let env = Env::default();
    let (client, _) = setup(&env);

    let user = Address::generate(&env);
    assert!(client.get_subscription_status(&user).is_none());
}

#[test]
fn test_subscribe_to_unknown_plan_fails() {
    let env = Env::default();
    env.ledger().set_timestamp(NOW);
    let (client, _) = setup(&env);

    let user = Address::generate(&env);
    let res = client.try_subscribe(&user, &999);
    assert!(res.is_err());
}

#[test]
fn test_double_subscribe_fails() {
    let env = Env::default();
    env.ledger().set_timestamp(NOW);
    let (client, _) = setup(&env);

    let user = Address::generate(&env);
    client.subscribe(&user, &1);

    let res = client.try_subscribe(&user, &1);
    assert!(res.is_err());
}

#[test]
fn test_resubscribe_after_expiry_is_allowed() {
    let env = Env::default();
    env.ledger().set_timestamp(NOW);
    let (client, _) = setup(&env);

    let user = Address::generate(&env);
    client.subscribe(&user, &1);

    // Move past the end of the first billing cycle.
    env.ledger().set_timestamp(NOW + INTERVAL + 1);

    client.subscribe(&user, &1);
    let status = client.get_subscription_status(&user).unwrap();
    assert!(status.active);
    assert_eq!(status.start_time, NOW + INTERVAL + 1);
    assert_eq!(status.expires_at, NOW + INTERVAL + 1 + INTERVAL);
}

#[test]
fn test_unsubscribe_without_subscription_fails() {
    let env = Env::default();
    let (client, _) = setup(&env);

    let user = Address::generate(&env);
    let res = client.try_unsubscribe(&user);
    assert!(res.is_err());
}

#[test]
fn test_double_unsubscribe_fails() {
    let env = Env::default();
    env.ledger().set_timestamp(NOW);
    let (client, _) = setup(&env);

    let user = Address::generate(&env);
    client.subscribe(&user, &1);
    client.unsubscribe(&user);

    let res = client.try_unsubscribe(&user);
    assert!(res.is_err());
}
