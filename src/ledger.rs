use std::collections::HashMap;

use crate::amount::Amount;

pub struct Transaction {
    pub client: u16,
    pub tx: u32,
    pub operation: Operation,
}

pub enum Operation {
    Deposit(Amount),
    Withdrawal(Amount),
    Dispute,
    Resolve,
    Chargeback,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Account {
    pub available: Amount,
    pub held: Amount,
    pub locked: bool,
}

impl Account {
    fn set_balances(&mut self, available: Amount, held: Amount) -> Result<(), &'static str> {
        let next = Self {
            available,
            held,
            ..*self
        };
        next.total()?;
        *self = next;
        Ok(())
    }

    pub fn total(&self) -> Result<Amount, &'static str> {
        self.available
            .checked_add(self.held)
            .ok_or("total overflow")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Deposit {
    client: u16,
    amount: Amount,
    state: DepositState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DepositState {
    Credited,
    Disputed,
}

#[derive(Default)]
pub struct Ledger {
    accounts: HashMap<u16, Account>,
    deposits: HashMap<u32, Deposit>,
}

impl Ledger {
    pub fn apply(&mut self, transaction: Transaction) -> Result<(), &'static str> {
        let client = transaction.client;
        let account = self.accounts.entry(client).or_default();
        match transaction.operation {
            Operation::Deposit(_) | Operation::Withdrawal(_) if account.locked => return Ok(()),
            Operation::Deposit(amount) => {
                if amount <= Amount::ZERO {
                    return Ok(());
                }
                let available = account
                    .available
                    .checked_add(amount)
                    .ok_or("available overflow")?;
                account.set_balances(available, account.held)?;
                self.deposits.insert(
                    transaction.tx,
                    Deposit {
                        client,
                        amount,
                        state: DepositState::Credited,
                    },
                );
            }
            Operation::Withdrawal(amount) => {
                if !can_withdraw(account.available, amount) {
                    return Ok(());
                }
                let available = account
                    .available
                    .checked_sub(amount)
                    .ok_or("available overflow")?;
                account.set_balances(available, account.held)?;
            }
            Operation::Dispute | Operation::Resolve | Operation::Chargeback => {
                let Some(deposit) = self.deposits.get_mut(&transaction.tx) else {
                    return Ok(());
                };
                if deposit.client != client {
                    return Ok(());
                }

                let amount = deposit.amount;
                match (transaction.operation, &deposit.state) {
                    (Operation::Dispute, DepositState::Credited) => {
                        let available = account
                            .available
                            .checked_sub(amount)
                            .ok_or("available overflow")?;
                        let held = account.held.checked_add(amount).ok_or("held overflow")?;
                        account.set_balances(available, held)?;
                        deposit.state = DepositState::Disputed;
                    }
                    (Operation::Resolve, DepositState::Disputed) => {
                        let available = account
                            .available
                            .checked_add(amount)
                            .ok_or("available overflow")?;
                        let held = account.held.checked_sub(amount).ok_or("held overflow")?;
                        account.set_balances(available, held)?;
                        deposit.state = DepositState::Credited;
                    }
                    (Operation::Chargeback, DepositState::Disputed) => {
                        let held = account.held.checked_sub(amount).ok_or("held overflow")?;
                        account.set_balances(account.available, held)?;
                        account.locked = true;
                        self.deposits.remove(&transaction.tx);
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }

    pub fn accounts(&self) -> &HashMap<u16, Account> {
        &self.accounts
    }
}

fn can_withdraw(available: Amount, amount: Amount) -> bool {
    amount > Amount::ZERO && amount <= available
}

#[cfg(test)]
mod tests {
    use super::*;

    fn transaction(client: u16, tx: u32, operation: Operation) -> Transaction {
        Transaction {
            client,
            tx,
            operation,
        }
    }

    #[test]
    fn declines_zero_but_accepts_the_last_unit() {
        let unit = "0.0001".parse().unwrap();
        assert!(!can_withdraw(unit, Amount::ZERO));
        assert!(can_withdraw(unit, unit));
    }

    #[test]
    fn retains_only_accepted_deposits_even_after_spending() {
        let mut ledger = Ledger::default();
        let first = Deposit {
            client: 42,
            amount: "1.2345".parse().unwrap(),
            state: DepositState::Credited,
        };
        let second = Deposit {
            client: 17,
            amount: "0.0001".parse().unwrap(),
            state: DepositState::Credited,
        };
        for (client, tx, operation) in [
            (42, 9, Operation::Deposit(first.amount)),
            (17, 0, Operation::Deposit(second.amount)),
            (42, 8, Operation::Withdrawal(first.amount)),
            (42, 7, Operation::Withdrawal(first.amount)),
            (17, 6, Operation::Deposit(Amount::ZERO)),
            (17, 5, Operation::Deposit("-1".parse().unwrap())),
        ] {
            ledger.apply(transaction(client, tx, operation)).unwrap();
        }
        assert_eq!(ledger.deposits, HashMap::from([(9, first), (0, second)]));
    }

    #[test]
    fn only_the_owner_can_dispute_a_deposit_after_it_arrives() {
        let mut ledger = Ledger::default();
        let credit = Deposit {
            client: 7,
            amount: "1.2345".parse().unwrap(),
            state: DepositState::Credited,
        };
        for request in [
            transaction(7, 1, Operation::Dispute),
            transaction(7, 1, Operation::Deposit(credit.amount)),
            transaction(7, 2, Operation::Deposit(credit.amount)),
            transaction(8, 1, Operation::Dispute),
        ] {
            ledger.apply(request).unwrap();
        }
        assert_eq!(ledger.accounts[&7].held, Amount::ZERO);
        assert_eq!(ledger.accounts[&8], Account::default());
        assert_eq!(ledger.deposits[&1], credit);

        ledger.apply(transaction(7, 1, Operation::Dispute)).unwrap();
        let disputed = Deposit {
            state: DepositState::Disputed,
            ..credit
        };
        assert_eq!(ledger.accounts[&7].held, credit.amount);
        assert_eq!(ledger.deposits, HashMap::from([(1, disputed), (2, credit)]));
    }

    #[test]
    fn resolution_restores_only_the_named_credit() {
        let mut ledger = Ledger::default();
        let amount = "0.1234".parse().unwrap();
        for tx in [1, 2] {
            ledger
                .apply(transaction(7, tx, Operation::Deposit(amount)))
                .unwrap();
            ledger
                .apply(transaction(7, tx, Operation::Dispute))
                .unwrap();
        }

        ledger.apply(transaction(7, 1, Operation::Resolve)).unwrap();
        let credit = Deposit {
            client: 7,
            amount,
            state: DepositState::Credited,
        };
        let held = Deposit {
            state: DepositState::Disputed,
            ..credit
        };
        assert_eq!(ledger.deposits, HashMap::from([(1, credit), (2, held)]));
    }

    #[test]
    fn chargeback_removes_only_the_reversed_deposit_and_blocks_new_credits() {
        let mut ledger = Ledger::default();
        let other = Deposit {
            client: 7,
            amount: "1.25".parse().unwrap(),
            state: DepositState::Disputed,
        };
        for (tx, operation) in [
            (1, Operation::Deposit("2".parse().unwrap())),
            (2, Operation::Deposit(other.amount)),
            (1, Operation::Dispute),
            (2, Operation::Dispute),
            (1, Operation::Chargeback),
            (3, Operation::Deposit("3".parse().unwrap())),
        ] {
            ledger.apply(transaction(7, tx, operation)).unwrap();
        }
        assert_eq!(ledger.deposits, HashMap::from([(2, other)]));
    }

    #[test]
    fn charging_back_one_client_preserves_another_clients_open_claim() {
        let mut ledger = Ledger::default();
        let other = Deposit {
            client: 8,
            amount: "1.25".parse().unwrap(),
            state: DepositState::Disputed,
        };
        for request in [
            transaction(7, 9, Operation::Deposit("2".parse().unwrap())),
            transaction(8, 2, Operation::Deposit(other.amount)),
            transaction(7, 9, Operation::Dispute),
            transaction(8, 2, Operation::Dispute),
            transaction(7, 9, Operation::Chargeback),
        ] {
            ledger.apply(request).unwrap();
        }

        let reversed = Account {
            locked: true,
            ..Account::default()
        };
        assert_eq!(ledger.accounts[&7], reversed);
        assert_eq!(
            ledger.accounts[&8],
            Account {
                held: other.amount,
                ..Account::default()
            }
        );
        assert_eq!(ledger.deposits.get(&2), Some(&other));

        ledger
            .apply(transaction(8, 2, Operation::Chargeback))
            .unwrap();
        assert_eq!(ledger.accounts[&7], reversed);
        assert_eq!(ledger.accounts[&8], reversed);
        assert!(ledger.deposits.is_empty());
    }

    fn assert_overflow_is_atomic(ledger: &mut Ledger, request: Transaction) {
        let accounts = ledger.accounts.clone();
        let deposits = ledger.deposits.clone();

        assert!(ledger.apply(request).is_err());
        assert_eq!(ledger.accounts, accounts);
        assert_eq!(ledger.deposits, deposits);
    }

    #[test]
    fn overflowing_credit_leaves_both_indexes_unchanged() {
        let mut ledger = Ledger::default();
        let max = "17014118346046923173168730371588410.5727".parse().unwrap();
        let unit = "0.0001".parse().unwrap();
        ledger
            .apply(transaction(7, 1, Operation::Deposit(max)))
            .unwrap();
        assert_overflow_is_atomic(&mut ledger, transaction(7, 2, Operation::Deposit(unit)));

        // After the hold, only the derived total would overflow.
        ledger.apply(transaction(7, 1, Operation::Dispute)).unwrap();
        assert_overflow_is_atomic(&mut ledger, transaction(7, 3, Operation::Deposit(unit)));
    }

    #[test]
    fn overflowing_hold_leaves_both_indexes_unchanged() {
        let mut ledger = Ledger::default();
        let max = "17014118346046923173168730371588410.5727".parse().unwrap();
        for (tx, operation) in [
            (1, Operation::Deposit(max)),
            (2, Operation::Withdrawal(max)),
            (1, Operation::Dispute),
            (3, Operation::Deposit("0.0001".parse().unwrap())),
        ] {
            ledger.apply(transaction(7, tx, operation)).unwrap();
        }
        assert_overflow_is_atomic(&mut ledger, transaction(7, 3, Operation::Dispute));
    }

    #[test]
    fn dispute_underflow_after_chargeback_preserves_the_locked_ledger() {
        let mut ledger = Ledger::default();
        let max = "17014118346046923173168730371588410.5727".parse().unwrap();
        let two_units = "0.0002".parse().unwrap();
        for (tx, operation) in [
            (1, Operation::Deposit(max)),
            (2, Operation::Withdrawal(max)),
            (3, Operation::Deposit(two_units)),
            (4, Operation::Withdrawal(two_units)),
            (1, Operation::Dispute),
            (1, Operation::Chargeback),
        ] {
            ledger.apply(transaction(7, tx, operation)).unwrap();
        }
        assert!(ledger.accounts[&7].locked);
        assert_overflow_is_atomic(&mut ledger, transaction(7, 3, Operation::Dispute));
    }
}
