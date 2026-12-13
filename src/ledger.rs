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
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Deposit {
    client: u16,
    amount: Amount,
}

#[derive(Default)]
pub struct Ledger {
    accounts: HashMap<u16, Amount>,
    deposits: HashMap<u32, Deposit>,
}

impl Ledger {
    pub fn apply(&mut self, transaction: Transaction) -> Result<(), &'static str> {
        let client = transaction.client;
        let available = self.accounts.entry(client).or_default();
        match transaction.operation {
            Operation::Deposit(amount) => {
                if amount > Amount::ZERO {
                    *available = available.checked_add(amount).ok_or("balance overflow")?;
                    self.deposits
                        .insert(transaction.tx, Deposit { client, amount });
                }
            }
            Operation::Withdrawal(amount) => {
                if can_withdraw(*available, amount) {
                    *available = available.checked_sub(amount).ok_or("balance overflow")?;
                }
            }
        }
        Ok(())
    }

    pub fn accounts(&self) -> &HashMap<u16, Amount> {
        &self.accounts
    }
}

fn can_withdraw(available: Amount, amount: Amount) -> bool {
    amount > Amount::ZERO && amount <= available
}

#[cfg(test)]
mod tests {
    use super::*;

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
        };
        let second = Deposit {
            client: 17,
            amount: "0.0001".parse().unwrap(),
        };
        for (client, tx, operation) in [
            (42, 9, Operation::Deposit(first.amount)),
            (17, 0, Operation::Deposit(second.amount)),
            (42, 8, Operation::Withdrawal(first.amount)),
            (42, 7, Operation::Withdrawal(first.amount)),
            (17, 6, Operation::Deposit(Amount::ZERO)),
            (17, 5, Operation::Deposit("-1".parse().unwrap())),
        ] {
            ledger
                .apply(Transaction {
                    client,
                    tx,
                    operation,
                })
                .unwrap();
        }
        assert_eq!(ledger.deposits, HashMap::from([(9, first), (0, second)]));
    }

    #[test]
    fn overflowing_credit_leaves_both_indexes_unchanged() {
        let mut ledger = Ledger::default();
        let credit = |tx, amount: &str| Transaction {
            client: 7,
            tx,
            operation: Operation::Deposit(amount.parse().unwrap()),
        };
        ledger
            .apply(credit(1, "17014118346046923173168730371588410.5727"))
            .unwrap();
        let accounts = ledger.accounts.clone();
        let deposits = ledger.deposits.clone();

        assert!(ledger.apply(credit(2, "0.0001")).is_err());
        assert_eq!(ledger.accounts, accounts);
        assert_eq!(ledger.deposits, deposits);
    }
}
