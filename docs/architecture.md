# Architecture: Soroban Subscription Service

## 1. High-Level Architecture
The system consists of a Soroban smart contract deployed on the Stellar network. It interacts with the standard Soroban Token Interface (SAC - Stellar Asset Contract) to transfer XLM or USDC between subscribers and the service provider.

## 2. Core Entities
- **Provider**: The entity offering the subscription service. This is the admin of the contract instance.
- **Subscriber**: The user paying for the subscription.
- **Subscription Definition**: A configuration created by the Provider defining a plan (e.g., "Pro Plan: 10 USDC / 30 days").
- **Subscription State**: The current active status of a user's subscription (e.g., expiration date, current tier).

## 3. Phase 1 Scope
Phase 1 focuses exclusively on scaffolding the core Soroban contract and its data structures.
Functions to be implemented:
- `initialize(admin: Address, token: Address)`: Sets the admin and the token string (e.g., USDC address).
- `create_subscription_def(admin: Address, plan_id: u32, amount: i128, interval: u64)`: A function for the admin to create a billing tier.

## 4. Contract Data Storage
- **Contract Data**: Persisted using Soroban's `env.storage().instance()`.
  - `Admin`: `Address`
  - `TokenIdentifier`: `Address`
  - `SubscriptionDefs`: `Map<u32, SubscriptionDef>` where `u32` is the plan ID.
