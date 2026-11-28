# CafePoints

## Project Title
CafePoints

## Project Description
CafePoints is a Soroban smart contract built on the Stellar Testnet for managing a coffee shop loyalty points system. It allows a shop administrator to initialize the contract, award points to customers, and inspect point balances, total issued points, and the current admin address. Customers can also redeem their own point balance while enforcing authorization, positive point values, and sufficient balance checks.

## Project Vision
The project aims to give coffee shop owners and customers a transparent, tamper-resistant loyalty points ledger on the Stellar network. Customers can verify their points and redemptions on-chain, while shop operators can run a straightforward rewards workflow without relying on manual off-chain tracking.

## Key Features
- **Contract Initialization (`init`):** Sets the initial `admin` address and initializes `TotalIssued` to `0` once; rejects repeated initialization (`AlreadyInitialized`).
- **Award Points (`add_points`):** Requires `admin` authentication and matching stored admin (`Unauthorized`), validates `points > 0` (`InvalidPoints`), updates the customer's `PointRecord` (`balance` and ledger `updated_at`), and increments `TotalIssued`.
- **Redeem Points (`redeem_points`):** Requires `customer` authentication, validates `points > 0` (`InvalidPoints`), checks that the customer has an existing record with enough `balance` (`InsufficientPoints`), deducts `points`, and updates `updated_at` (currently taking `_reward: String` without storing or validating reward items on-chain).
- **Read Queries (`get_points`, `get_total_issued`, `get_admin`):** Returns a customer's current point balance (defaulting to `0` if none), total issued points across the contract, or the stored admin address (returning `NotInitialized` if uninitialized).

## Usage Instructions
1. **Initialize the contract (`init`):** Call `init` with `--admin` set to the shop owner's address so `DataKey::Admin` and `DataKey::TotalIssued` are initialized before awarding points.
2. **Add points to a customer (`add_points`):** Call `add_points` authenticated as the stored `admin` with `--admin`, `--customer`, and positive `--points` to credit the customer's balance and increase `TotalIssued`.
3. **Redeem customer points (`redeem_points`):** Call `redeem_points` authenticated as the `customer` with `--customer`, positive `--points`, and `--reward` to deduct points from their `PointRecord` balance.
4. **Query contract state (`get_points`, `get_total_issued`, `get_admin`):** Call these read functions to check a customer's balance, total points issued, or the current admin address.

## Future Scope
- Persist, validate, or emit events for reward redemption details (`_reward`) instead of ignoring the parameter in contract storage.
- Add contract events (`env.events()`) for initialization, point issuance, and point redemptions to simplify off-chain indexing.
- Build a web or mobile interface for baristas and customers to interact with `CafePoints` more easily.

## Technology Stack
- Rust and soroban-sdk
- Stellar testnet
- Stellar CLI

## Contract Detail
Contract ID: CBTB3K2H5CYCAVMUP6M5N72SGGPG7FK3LNVYCPI4WYUQEYE4JMAGBWEQ
Deployer: GCF3KHH2ZRIVH3KV6NSTYI3EFGPVHBI7PCPDXLYFIVLFEJSE6NKFUMEN
![Contract on Stellar Expert](image.png)