use std::collections::HashMap;

use crate::amount::Amount;

#[derive(Default)]
pub struct Ledger {
    accounts: HashMap<u16, Amount>,
}

impl Ledger {
    pub fn deposit(&mut self, client: u16, amount: Amount) -> Result<(), &'static str> {
        let available = self.accounts.entry(client).or_default();
        if amount > Amount::ZERO {
            *available = available.checked_add(amount).ok_or("balance overflow")?;
        }
        Ok(())
    }

    pub fn accounts(&self) -> &HashMap<u16, Amount> {
        &self.accounts
    }
}
