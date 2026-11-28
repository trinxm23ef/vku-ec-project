#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, Address, Env, String,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ContractError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    InvalidPoints = 4,
    InsufficientPoints = 5,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PointRecord {
    pub balance: i128,
    pub updated_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Admin,
    Customer(Address),
    TotalIssued,
}

#[contract]
pub struct CafePointsContract;

#[contractimpl]
impl CafePointsContract {
    // Khởi tạo contract một lần duy nhất với địa chỉ chủ quán (admin).
    pub fn init(env: Env, admin: Address) -> Result<(), ContractError> {
        admin.require_auth();
        if env.storage().persistent().has(&DataKey::Admin) {
            return Err(ContractError::AlreadyInitialized);
        }

        env.storage().persistent().set(&DataKey::Admin, &admin);
        env.storage().persistent().set(&DataKey::TotalIssued, &0_i128);
        Ok(())
    }

    // Chủ quán cộng điểm cho khách hàng và cập nhật tổng điểm đã phát ra.
    pub fn add_points(
        env: Env,
        admin: Address,
        customer: Address,
        points: i128,
    ) -> Result<i128, ContractError> {
        admin.require_auth();
        if points <= 0 {
            return Err(ContractError::InvalidPoints);
        }

        let stored_admin: Address = env
            .storage()
            .persistent()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)?;

        if admin != stored_admin {
            return Err(ContractError::Unauthorized);
        }

        let now: u64 = env.ledger().timestamp();
        let cust_key = DataKey::Customer(customer.clone());
        let current_record: PointRecord = env
            .storage()
            .persistent()
            .get(&cust_key)
            .unwrap_or(PointRecord {
                balance: 0,
                updated_at: now,
            });

        let new_balance = current_record
            .balance
            .checked_add(points)
            .ok_or(ContractError::InvalidPoints)?;

        let total_issued: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::TotalIssued)
            .unwrap_or(0);

        let new_total = total_issued
            .checked_add(points)
            .ok_or(ContractError::InvalidPoints)?;

        let updated_record = PointRecord {
            balance: new_balance,
            updated_at: now,
        };

        env.storage().persistent().set(&cust_key, &updated_record);
        env.storage().persistent().set(&DataKey::TotalIssued, &new_total);

        Ok(new_balance)
    }

    // Khách hàng tự đổi điểm của mình để lấy ưu đãi.
    pub fn redeem_points(
        env: Env,
        customer: Address,
        points: i128,
        _reward: String,
    ) -> Result<i128, ContractError> {
        customer.require_auth();
        if points <= 0 {
            return Err(ContractError::InvalidPoints);
        }

        let cust_key = DataKey::Customer(customer.clone());
        let current_record: PointRecord = env
            .storage()
            .persistent()
            .get(&cust_key)
            .ok_or(ContractError::InsufficientPoints)?;

        if current_record.balance < points {
            return Err(ContractError::InsufficientPoints);
        }

        let new_balance = current_record
            .balance
            .checked_sub(points)
            .ok_or(ContractError::InsufficientPoints)?;

        let updated_record = PointRecord {
            balance: new_balance,
            updated_at: env.ledger().timestamp(),
        };

        env.storage().persistent().set(&cust_key, &updated_record);
        Ok(new_balance)
    }

    // Xem số điểm hiện có của một khách hàng.
    pub fn get_points(env: Env, customer: Address) -> i128 {
        let cust_key = DataKey::Customer(customer);
        env.storage()
            .persistent()
            .get(&cust_key)
            .map(|r: PointRecord| r.balance)
            .unwrap_or(0)
    }

    // Xem tổng số điểm đã phát ra từ trước đến nay.
    pub fn get_total_issued(env: Env) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::TotalIssued)
            .unwrap_or(0)
    }

    // Xem địa chỉ chủ quán hiện tại.
    pub fn get_admin(env: Env) -> Result<Address, ContractError> {
        env.storage()
            .persistent()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)
    }
}