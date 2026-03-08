#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    TokenIdentifier,
    SubscriptionDef(u32), // plan_id
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SubscriptionDef {
    pub amount: i128,
    pub interval: u64, // Interval in seconds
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
        env.storage().instance().set(&DataKey::TokenIdentifier, &token);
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
        env.storage().instance().get(&DataKey::SubscriptionDef(plan_id))
    }
}

mod test;
