//! Stellar Payments Demo — EscrowedPayment contract.
//!
//! A sender locks a Stellar token amount in escrow for a recipient, with a
//! release time (unix timestamp). The recipient can claim the funds only at
//! or after the release time; the sender can take the funds back only
//! before the release time.
//!
//! Rules enforced on-chain:
//! - `create_payment` is sender-only (`require_auth`) and moves the amount
//!   from the sender into the contract with a real token transfer.
//! - `release` only works at or after `release_time`, and only once.
//! - `refund` is sender-only (`require_auth`) and only works before
//!   `release_time`, and only once.
//! - Amounts must be greater than zero and the release time must be in the
//!   future (relative to the ledger timestamp) at creation.
//!
//! Source only — this contract is NOT deployed anywhere, and no contract
//! address is claimed in this repo.

#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env, Map,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Payments,
    PaymentCount,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PaymentStatus {
    Funded,
    Released,
    Refunded,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Payment {
    pub sender: Address,
    pub recipient: Address,
    pub amount: i128,
    pub token: Address,
    pub release_time: u64,
    pub status: PaymentStatus,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum EscrowError {
    InvalidAmount = 1,
    ReleaseTimeInPast = 2,
    PaymentNotFound = 3,
    TooEarly = 4,
    TooLate = 5,
    AlreadyReleased = 6,
    AlreadyRefunded = 7,
}

#[contract]
pub struct EscrowedPayment;

/// Emitted by `create_payment`.
#[contractevent(topics = ["created"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaymentCreated {
    #[topic]
    pub payment_id: u64,
    pub sender: Address,
    pub recipient: Address,
    pub amount: i128,
    pub token: Address,
    pub release_time: u64,
}

/// Emitted by `release`.
#[contractevent(topics = ["released"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaymentReleased {
    #[topic]
    pub payment_id: u64,
    pub recipient: Address,
    pub amount: i128,
}

/// Emitted by `refund`.
#[contractevent(topics = ["refunded"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaymentRefunded {
    #[topic]
    pub payment_id: u64,
    pub sender: Address,
    pub amount: i128,
}

fn get_payments(env: &Env) -> Map<u64, Payment> {
    env.storage()
        .instance()
        .get(&DataKey::Payments)
        .unwrap_or(Map::new(env))
}

fn get_payment(env: &Env, payment_id: u64) -> Result<Payment, EscrowError> {
    get_payments(env)
        .get(payment_id)
        .ok_or(EscrowError::PaymentNotFound)
}

fn set_payment(env: &Env, payment_id: u64, payment: &Payment) {
    let mut payments = get_payments(env);
    payments.set(payment_id, payment.clone());
    env.storage().instance().set(&DataKey::Payments, &payments);
}

#[contractimpl]
impl EscrowedPayment {
    /// Create an escrowed payment. Sender-only: the sender authorizes the
    /// call and the amount is transferred from the sender into this
    /// contract. The amount must be greater than zero and `release_time`
    /// must be after the current ledger timestamp. Returns the payment id.
    pub fn create_payment(
        env: Env,
        sender: Address,
        recipient: Address,
        amount: i128,
        token: Address,
        release_time: u64,
    ) -> Result<u64, EscrowError> {
        if amount <= 0 {
            return Err(EscrowError::InvalidAmount);
        }
        if release_time <= env.ledger().timestamp() {
            return Err(EscrowError::ReleaseTimeInPast);
        }
        sender.require_auth();
        let token_client = token::Client::new(&env, &token);
        let contract_address = env.current_contract_address();
        token_client.transfer(&sender, &contract_address, &amount);
        let payment_id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::PaymentCount)
            .unwrap_or(0);
        let payment = Payment {
            sender: sender.clone(),
            recipient: recipient.clone(),
            amount,
            token: token.clone(),
            release_time,
            status: PaymentStatus::Funded,
        };
        set_payment(&env, payment_id, &payment);
        env.storage()
            .instance()
            .set(&DataKey::PaymentCount, &(payment_id + 1));
        PaymentCreated {
            payment_id,
            sender,
            recipient,
            amount,
            token,
            release_time,
        }
        .publish(&env);
        Ok(payment_id)
    }

    /// Release an escrowed payment to the recipient. Callable by anyone,
    /// but only at or after `release_time`, and only while the payment is
    /// still funded. Pays the full amount to the recipient with a real
    /// token transfer.
    pub fn release(env: Env, payment_id: u64) -> Result<(), EscrowError> {
        let mut payment = get_payment(&env, payment_id)?;
        match payment.status {
            PaymentStatus::Released => return Err(EscrowError::AlreadyReleased),
            PaymentStatus::Refunded => return Err(EscrowError::AlreadyRefunded),
            PaymentStatus::Funded => {}
        }
        if env.ledger().timestamp() < payment.release_time {
            return Err(EscrowError::TooEarly);
        }
        let token_client = token::Client::new(&env, &payment.token);
        let contract_address = env.current_contract_address();
        token_client.transfer(&contract_address, &payment.recipient, &payment.amount);
        payment.status = PaymentStatus::Released;
        set_payment(&env, payment_id, &payment);
        PaymentReleased {
            payment_id,
            recipient: payment.recipient,
            amount: payment.amount,
        }
        .publish(&env);
        Ok(())
    }

    /// Refund an escrowed payment to the sender. Sender-only and only
    /// before `release_time`, and only while the payment is still funded.
    /// Returns the full amount to the sender with a real token transfer.
    pub fn refund(env: Env, payment_id: u64) -> Result<(), EscrowError> {
        let mut payment = get_payment(&env, payment_id)?;
        match payment.status {
            PaymentStatus::Released => return Err(EscrowError::AlreadyReleased),
            PaymentStatus::Refunded => return Err(EscrowError::AlreadyRefunded),
            PaymentStatus::Funded => {}
        }
        if env.ledger().timestamp() >= payment.release_time {
            return Err(EscrowError::TooLate);
        }
        payment.sender.require_auth();
        let token_client = token::Client::new(&env, &payment.token);
        let contract_address = env.current_contract_address();
        token_client.transfer(&contract_address, &payment.sender, &payment.amount);
        payment.status = PaymentStatus::Refunded;
        set_payment(&env, payment_id, &payment);
        PaymentRefunded {
            payment_id,
            sender: payment.sender,
            amount: payment.amount,
        }
        .publish(&env);
        Ok(())
    }

    // -- Views --

    /// The stored payment, or `None` if the id does not exist.
    pub fn payment(env: Env, payment_id: u64) -> Option<Payment> {
        get_payments(&env).get(payment_id)
    }

    /// Number of payments created so far (also the next payment id).
    pub fn payment_count(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::PaymentCount)
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::{Address as _, Ledger, MockAuth, MockAuthInvoke};
    use soroban_sdk::{Env, IntoVal};

    const NOW: u64 = 1_000_000;
    const RELEASE_TIME: u64 = NOW + 86_400;

    fn setup(env: &Env) -> (Address, EscrowedPaymentClient<'_>) {
        env.mock_all_auths();
        let contract_id = env.register(EscrowedPayment, ());
        let client = EscrowedPaymentClient::new(env, &contract_id);
        (contract_id, client)
    }

    fn setup_token(env: &Env) -> (Address, token::Client<'_>, token::StellarAssetClient<'_>) {
        let admin = Address::generate(env);
        let token_id = env.register_stellar_asset_contract_v2(admin).address();
        let client = token::Client::new(env, &token_id);
        let sac = token::StellarAssetClient::new(env, &token_id);
        (token_id, client, sac)
    }

    fn fund_payment(
        env: &Env,
        client: &EscrowedPaymentClient,
        token_id: &Address,
        sender: &Address,
        recipient: &Address,
        amount: i128,
    ) -> u64 {
        client.create_payment(sender, recipient, &amount, token_id, &RELEASE_TIME)
    }

    #[test]
    fn create_stores_payment_and_collects_funds() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let (contract_id, client) = setup(&env);
        let (token_id, token_client, sac) = setup_token(&env);
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        sac.mint(&sender, &10_000_000);
        let id = fund_payment(&env, &client, &token_id, &sender, &recipient, 1_000_000);
        assert_eq!(id, 0);
        assert_eq!(client.payment_count(), 1);
        let payment = client.payment(&0).unwrap();
        assert_eq!(payment.sender, sender);
        assert_eq!(payment.recipient, recipient);
        assert_eq!(payment.amount, 1_000_000);
        assert_eq!(payment.token, token_id);
        assert_eq!(payment.release_time, RELEASE_TIME);
        assert_eq!(payment.status, PaymentStatus::Funded);
        assert_eq!(token_client.balance(&contract_id), 1_000_000);
        assert_eq!(token_client.balance(&sender), 9_000_000);
    }

    #[test]
    fn create_zero_amount_fails() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let (_, client) = setup(&env);
        let (token_id, _, _) = setup_token(&env);
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        assert_eq!(
            client.try_create_payment(&sender, &recipient, &0, &token_id, &RELEASE_TIME),
            Err(Ok(EscrowError::InvalidAmount))
        );
    }

    #[test]
    fn create_past_release_time_fails() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let (_, client) = setup(&env);
        let (token_id, _, _) = setup_token(&env);
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        assert_eq!(
            client.try_create_payment(&sender, &recipient, &100, &token_id, &NOW),
            Err(Ok(EscrowError::ReleaseTimeInPast))
        );
        assert_eq!(
            client.try_create_payment(&sender, &recipient, &100, &token_id, &(NOW - 1)),
            Err(Ok(EscrowError::ReleaseTimeInPast))
        );
    }

    #[test]
    fn non_sender_cannot_create() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let contract_id = env.register(EscrowedPayment, ());
        let client = EscrowedPaymentClient::new(&env, &contract_id);
        let (token_id, _, _) = setup_token(&env);
        let sender = Address::generate(&env);
        let attacker = Address::generate(&env);
        let recipient = Address::generate(&env);
        // Only the real sender's create_payment call is authorized; a call
        // naming the attacker as sender has no matching authorization.
        client
            .mock_auths(&[MockAuth {
                address: &sender,
                invoke: &MockAuthInvoke {
                    contract: &contract_id,
                    fn_name: "create_payment",
                    args: soroban_sdk::vec![
                        &env,
                        sender.clone().into_val(&env),
                        recipient.clone().into_val(&env),
                        100i128.into_val(&env),
                        token_id.clone().into_val(&env),
                        RELEASE_TIME.into_val(&env)
                    ],
                    sub_invokes: &[],
                },
            }])
            .try_create_payment(&attacker, &recipient, &100, &token_id, &RELEASE_TIME)
            .unwrap_err();
    }

    #[test]
    fn release_before_release_time_fails() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let (_, client) = setup(&env);
        let (token_id, _, sac) = setup_token(&env);
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        sac.mint(&sender, &10_000_000);
        let id = fund_payment(&env, &client, &token_id, &sender, &recipient, 1_000_000);
        assert_eq!(client.try_release(&id), Err(Ok(EscrowError::TooEarly)));
    }

    #[test]
    fn release_at_release_time_pays_recipient_exact() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let (contract_id, client) = setup(&env);
        let (token_id, token_client, sac) = setup_token(&env);
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        sac.mint(&sender, &10_000_000);
        let id = fund_payment(&env, &client, &token_id, &sender, &recipient, 1_000_000);
        env.ledger().set_timestamp(RELEASE_TIME);
        client.release(&id);
        assert_eq!(token_client.balance(&recipient), 1_000_000);
        assert_eq!(token_client.balance(&contract_id), 0);
        assert_eq!(client.payment(&id).unwrap().status, PaymentStatus::Released);
    }

    #[test]
    fn release_after_release_time_pays_recipient_exact() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let (_, client) = setup(&env);
        let (token_id, token_client, sac) = setup_token(&env);
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        sac.mint(&sender, &10_000_000);
        let id = fund_payment(&env, &client, &token_id, &sender, &recipient, 500_000);
        env.ledger().set_timestamp(RELEASE_TIME + 10_000);
        client.release(&id);
        assert_eq!(token_client.balance(&recipient), 500_000);
        assert_eq!(client.payment(&id).unwrap().status, PaymentStatus::Released);
    }

    #[test]
    fn refund_before_release_time_returns_funds() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let (contract_id, client) = setup(&env);
        let (token_id, token_client, sac) = setup_token(&env);
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        sac.mint(&sender, &10_000_000);
        let id = fund_payment(&env, &client, &token_id, &sender, &recipient, 1_000_000);
        assert_eq!(token_client.balance(&sender), 9_000_000);
        client.refund(&id);
        assert_eq!(token_client.balance(&sender), 10_000_000);
        assert_eq!(token_client.balance(&contract_id), 0);
        assert_eq!(token_client.balance(&recipient), 0);
        assert_eq!(client.payment(&id).unwrap().status, PaymentStatus::Refunded);
    }

    #[test]
    fn refund_at_release_time_fails() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let (_, client) = setup(&env);
        let (token_id, _, sac) = setup_token(&env);
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        sac.mint(&sender, &10_000_000);
        let id = fund_payment(&env, &client, &token_id, &sender, &recipient, 1_000_000);
        env.ledger().set_timestamp(RELEASE_TIME);
        assert_eq!(client.try_refund(&id), Err(Ok(EscrowError::TooLate)));
    }

    #[test]
    fn non_sender_cannot_refund() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let contract_id = env.register(EscrowedPayment, ());
        let client = EscrowedPaymentClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let token_id = env.register_stellar_asset_contract_v2(admin.clone()).address();
        let sac = token::StellarAssetClient::new(&env, &token_id);
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        // Mint with only the admin's mint authorized (mock_all_auths is
        // never enabled in this test, so no other auth is mocked).
        sac.mock_auths(&[MockAuth {
            address: &admin,
            invoke: &MockAuthInvoke {
                contract: &token_id,
                fn_name: "mint",
                args: soroban_sdk::vec![
                    &env,
                    sender.clone().into_val(&env),
                    10_000_000i128.into_val(&env)
                ],
                sub_invokes: &[],
            },
        }])
        .mint(&sender, &10_000_000);
        // Only the create_payment call is authorized for the sender (with
        // its token-transfer sub-invoke); the refund call has no matching
        // authorization, so require_auth fails.
        client
            .mock_auths(&[MockAuth {
                address: &sender,
                invoke: &MockAuthInvoke {
                    contract: &contract_id,
                    fn_name: "create_payment",
                    args: soroban_sdk::vec![
                        &env,
                        sender.clone().into_val(&env),
                        recipient.clone().into_val(&env),
                        1_000_000i128.into_val(&env),
                        token_id.clone().into_val(&env),
                        RELEASE_TIME.into_val(&env)
                    ],
                    sub_invokes: &[MockAuthInvoke {
                        contract: &token_id,
                        fn_name: "transfer",
                        args: soroban_sdk::vec![
                            &env,
                            sender.clone().into_val(&env),
                            contract_id.clone().into_val(&env),
                            1_000_000i128.into_val(&env)
                        ],
                        sub_invokes: &[],
                    }],
                },
            }])
            .create_payment(&sender, &recipient, &1_000_000, &token_id, &RELEASE_TIME);
        assert!(client.try_refund(&0).is_err());
    }

    #[test]
    fn double_release_fails() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let (_, client) = setup(&env);
        let (token_id, _, sac) = setup_token(&env);
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        sac.mint(&sender, &10_000_000);
        let id = fund_payment(&env, &client, &token_id, &sender, &recipient, 1_000_000);
        env.ledger().set_timestamp(RELEASE_TIME);
        client.release(&id);
        assert_eq!(
            client.try_release(&id),
            Err(Ok(EscrowError::AlreadyReleased))
        );
    }

    #[test]
    fn release_after_refund_fails() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let (_, client) = setup(&env);
        let (token_id, _, sac) = setup_token(&env);
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        sac.mint(&sender, &10_000_000);
        let id = fund_payment(&env, &client, &token_id, &sender, &recipient, 1_000_000);
        client.refund(&id);
        env.ledger().set_timestamp(RELEASE_TIME);
        assert_eq!(
            client.try_release(&id),
            Err(Ok(EscrowError::AlreadyRefunded))
        );
    }

    #[test]
    fn refund_after_release_fails() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let (_, client) = setup(&env);
        let (token_id, _, sac) = setup_token(&env);
        let sender = Address::generate(&env);
        let recipient = Address::generate(&env);
        sac.mint(&sender, &10_000_000);
        let id = fund_payment(&env, &client, &token_id, &sender, &recipient, 1_000_000);
        env.ledger().set_timestamp(RELEASE_TIME);
        client.release(&id);
        assert_eq!(
            client.try_refund(&id),
            Err(Ok(EscrowError::AlreadyReleased))
        );
    }

    #[test]
    fn unknown_payment_fails() {
        let env = Env::default();
        env.ledger().set_timestamp(NOW);
        let (_, client) = setup(&env);
        assert_eq!(client.payment(&99), None);
        assert_eq!(
            client.try_release(&99),
            Err(Ok(EscrowError::PaymentNotFound))
        );
        assert_eq!(
            client.try_refund(&99),
            Err(Ok(EscrowError::PaymentNotFound))
        );
    }
}
