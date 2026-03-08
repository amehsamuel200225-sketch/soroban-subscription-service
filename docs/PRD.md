# Product Requirements Document: Soroban Subscription Service

## 1. Overview
The Soroban Subscription Service is a middleware smart contract framework built on the Stellar network using Soroban. It provides SaaS (Software as a Service) providers with a native, decentralized way to accept recurring payments (e.g., in XLM or USDC) without relying on traditional fiat payment gateways.

## 2. Problem Statement
SaaS platforms and Web3 dApps lack a standardized, native method for managing recurring subscriptions on the Stellar network. Providers must either build custom smart contracts from scratch or manually track and invoice users.

## 3. Solution
A reusable "Subscription Contract" factory and core implementation that handles:
- Defining subscription tiers (e.g., Basic, Pro) and billing cycles (e.g., monthly, yearly).
- Registering users to these subscriptions.
- Handling payment execution natively.

## 4. Development Phases
- **Phase 1: Architecture & Scaffolding** - Core smart contract data structures, initialization, and registering a new subscription definition.
- **Phase 2: User Subscriptions** - Allowing users to subscribe and unsubscribe.
- **Phase 3: Recurring Payments Execution** - Implementing the mechanism for providers to trigger the collection of the next billing cycle's payment.
- **Phase 4: Advanced Features & Deployment** - Grace periods, pausing subscriptions, frontend integration, and mainnet deployment.
