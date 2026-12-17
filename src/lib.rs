#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    TokenIdentifier,
    SubscriptionDef(u32),  // plan_id
    Subscription(Address), // subscriber
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SubscriptionDef {
    pub amount: i128,
    pub interval: u64, // Interval in seconds
}

/// The subscription state of a single subscriber.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SubscriptionStatus {
    pub plan_id: u32,
    pub active: bool,
    pub start_time: u64, // Timestamp when the subscription started
    pub expires_at: u64, // End of the current billing cycle
}

#[contract]
pub struct SubscriptionContract;

#[contractimpl]
impl SubscriptionContract {
    pub fn initialize(env: Env, admin: Address, token: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::TokenIdentifier, &token);
    }

    pub fn create_subscription_def(env: Env, plan_id: u32, amount: i128, interval: u64) {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();

        let key = DataKey::SubscriptionDef(plan_id);

        if env.storage().instance().has(&key) {
            panic!("subscription def already exists");
        }

        let def = SubscriptionDef { amount, interval };
        env.storage().instance().set(&key, &def);
    }

    pub fn get_subscription_def(env: Env, plan_id: u32) -> Option<SubscriptionDef> {
        env.storage()
            .instance()
            .get(&DataKey::SubscriptionDef(plan_id))
    }

    /// Subscribe `user` to the plan identified by `plan_id`.
    ///
    /// The subscriber must authorize the call. The first billing cycle starts
    /// immediately and ends after the plan's `interval` seconds.
    pub fn subscribe(env: Env, user: Address, plan_id: u32) {
        user.require_auth();

        let def_key = DataKey::SubscriptionDef(plan_id);
        let def: SubscriptionDef = match env.storage().instance().get(&def_key) {
            Some(def) => def,
            None => panic!("subscription def does not exist"),
        };

        let key = DataKey::Subscription(user.clone());
        let existing: Option<SubscriptionStatus> = env.storage().instance().get(&key);
        if let Some(status) = existing {
            let now = env.ledger().timestamp();
            if status.active && now < status.expires_at {
                panic!("already subscribed");
            }
        }

        let now = env.ledger().timestamp();
        let status = SubscriptionStatus {
            plan_id,
            active: true,
            start_time: now,
            expires_at: now + def.interval,
        };
        env.storage().instance().set(&key, &status);
    }

    /// Cancel `user`'s subscription. The current billing cycle runs out
    /// naturally; no further payments can be collected afterwards.
    pub fn unsubscribe(env: Env, user: Address) {
        user.require_auth();

        let key = DataKey::Subscription(user);
        let mut status: SubscriptionStatus = match env.storage().instance().get(&key) {
            Some(status) => status,
            None => panic!("no subscription found"),
        };
        if !status.active {
            panic!("subscription already inactive");
        }

        status.active = false;
        env.storage().instance().set(&key, &status);
    }

    /// Returns the stored subscription state of `user`, if any.
    pub fn get_subscription_status(env: Env, user: Address) -> Option<SubscriptionStatus> {
        env.storage().instance().get(&DataKey::Subscription(user))
    }
}

mod test;
