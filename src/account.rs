use std::{collections::HashMap, num::ParseFloatError};

use anyhow::Result as AnyResult;
use csv::StringRecord;

const DEPOSIT: &str = "deposit";
const WITHDRAWAL: &str = "withdrawal";
const DISPUTE: &str = "dispute";
const RESOLVE: &str = "resolve";
const CHARGEBACK: &str = "chargeback";

#[derive(Debug, Default)]
pub struct Account {
    pub(crate) available: f64,
    pub(crate) held: f64,
    // At the moment, this only tracks deposits
    // since the directions imply only tracking
    // and disputing additions to the client account.
    // Presumably, withdrawals would be disputable as
    // well.
    transactions: HashMap<TxID, Amount>,
    disputed: HashMap<TxID, Amount>,
    pub(crate) locked: bool,
}

type TxID = u32;
type Amount = f64;

impl Account {
    pub fn total(&self) -> f64 {
        self.available + self.held
    }

    pub fn deposit(&mut self, tx: TxID, amount: Amount) {
        if !self.locked {
            self.available += amount;
            self.transactions.insert(tx, amount);
        }
    }

    pub fn withdraw(&mut self, tx: TxID, amount: Amount) {
        if !self.locked && self.available >= amount {
            self.available -= amount;
        }
    }

    /// A dispute represents a client's claim that a transaction
    /// was erroneous and should be reversed. Available funds should
    /// decrease by the amount disputed, held funds should
    /// increase by the amount disputed. If the tx specified by the dispute
    /// doesn't exist you can ignore.
    pub fn dispute(&mut self, tx: TxID) {
        if let Some(&amount) = self.transactions.get(&tx) {
            if self.available >= amount {
                self.available -= amount;
                self.held += amount;
                self.disputed.insert(tx, amount);
            }
        }
    }

    /// A resolve represents a resolution to a dispute. Clients held funds should
    /// decrease by the amount no longer disputed, their available funds should
    /// increase by the amount no longer disputed. If the tx specified doesn't exist,
    /// or the tx isn't under dispute, you can ignore
    pub fn resolve(&mut self, tx: TxID) {
        if let Some(amount) = self.disputed.remove(&tx) {
            self.held -= amount;
            self.available += amount;
        }
    }

    /// Represents the client reversing a transaction. The clients held funds and
    /// total funds should decrease by the amount previously disputed. If a chargeback
    /// occurs the client's account should be immediately frozen.
    pub fn chargeback(&mut self, tx: TxID) {
        if let Some(amount) = self.disputed.remove(&tx) {
            self.held -= amount;
            self.locked = true;
        }
    }
}

pub struct Accounts {
    accounts: HashMap<u16, Account>,
}

impl Accounts {
    pub fn from_iter<S: Iterator<Item = Result<StringRecord, csv::Error>>>(
        s: S,
    ) -> AnyResult<Self> {
        let mut accounts: HashMap<u16, Account> = HashMap::with_capacity(32);
        for result in s {
            let record: StringRecord = result?;
            let tx_type = record[0].trim();
            let client_id: u16 = record[1].trim().parse()?;
            let tx: u32 = record[2].trim().parse()?;

            // if account doesn't exist, init default
            let account = accounts.entry(client_id).or_default();

            match tx_type {
                DEPOSIT => {
                    // amount is required for deposit
                    account.deposit(tx, parse_f64(&record[3])?);
                }
                WITHDRAWAL => {
                    // amount is required for withdrawal
                    account.withdraw(tx, parse_f64(&record[3])?);
                }
                DISPUTE => {
                    account.dispute(tx);
                }
                RESOLVE => {
                    account.resolve(tx);
                }
                CHARGEBACK => {
                    account.chargeback(tx);
                }
                _ => {}
            }
        }

        Ok(Self { accounts })
    }

    pub fn get(&self, id: &u16) -> Option<&Account> {
        self.accounts.get(id)
    }
}

impl IntoIterator for Accounts {
    type Item = (u16, Account);
    type IntoIter = <HashMap<u16, Account> as IntoIterator>::IntoIter;

    fn into_iter(self) -> Self::IntoIter {
        self.accounts.into_iter()
    }
}

#[inline(always)]
fn parse_f64(s: &str) -> Result<f64, ParseFloatError> {
    s.trim().parse::<f64>()
}

#[cfg(test)]
mod tests {
    use csv::StringRecord;

    #[test]
    fn test_deposit() {
        let records = vec![StringRecord::from(vec!["deposit", "1", "1", "10.00"])];

        let accounts = super::Accounts::from_iter(records.into_iter().map(|r| Ok(r))).unwrap();

        let acct = accounts.get(&1).unwrap();

        assert_eq!(acct.available, 10.);
        assert_eq!(acct.total(), 10.);
    }

    #[test]
    fn test_withdrawal_available() {
        let records = vec![
            StringRecord::from(vec!["deposit", "1", "1", "10.00"]),
            StringRecord::from(vec!["withdrawal", "1", "2", "2.00"]),
        ];

        let accounts = super::Accounts::from_iter(records.into_iter().map(Ok)).unwrap();

        let acct = accounts.get(&1).unwrap();
        assert_eq!(acct.available, 8.);
        assert_eq!(acct.total(), 8.);
    }

    #[test]
    fn test_withdrawal_too_much_ignored() {
        let records = vec![
            StringRecord::from(vec!["deposit", "1", "1", "10.00"]),
            StringRecord::from(vec!["withdrawal", "1", "2", "11.00"]),
        ];

        let accounts = super::Accounts::from_iter(records.into_iter().map(Ok)).unwrap();

        let acct = accounts.get(&1).unwrap();
        assert_eq!(acct.available, 10.);
        assert_eq!(acct.total(), 10.);
    }

    #[test]
    fn test_dispute() {
        let records = vec![
            StringRecord::from(vec!["deposit", "1", "1", "10.00"]),
            StringRecord::from(vec!["deposit", "1", "2", "5.00"]),
            StringRecord::from(vec!["dispute", "1", "1"]),
        ];

        let accounts = super::Accounts::from_iter(records.into_iter().map(Ok)).unwrap();

        let acct = accounts.get(&1).unwrap();
        assert_eq!(acct.available, 5.);
        assert_eq!(acct.held, 10.);
        assert_eq!(acct.total(), 15.);
    }

    #[test]
    fn test_dispute_resolve() {
        let records = vec![
            StringRecord::from(vec!["deposit", "1", "1", "10.00"]),
            StringRecord::from(vec!["deposit", "1", "2", "5.00"]),
            StringRecord::from(vec!["dispute", "1", "1"]),
            StringRecord::from(vec!["deposit", "1", "3", "5.00"]),
            StringRecord::from(vec!["resolve", "1", "1"]),
        ];

        let accounts = super::Accounts::from_iter(records.into_iter().map(Ok)).unwrap();

        let acct = accounts.get(&1).unwrap();

        assert_eq!(acct.available, 20.);
        assert_eq!(acct.held, 0.);
        assert_eq!(acct.total(), 20.);
    }

    #[test]
    fn test_dispute_chargeback() {
        let records = vec![
            StringRecord::from(vec!["deposit", "1", "1", "10.00"]),
            StringRecord::from(vec!["deposit", "1", "2", "5.00"]),
            StringRecord::from(vec!["dispute", "1", "1"]),
            StringRecord::from(vec!["deposit", "1", "3", "5.00"]),
            StringRecord::from(vec!["chargeback", "1", "1"]),
        ];

        let accounts = super::Accounts::from_iter(records.into_iter().map(Ok)).unwrap();

        let acct = accounts.get(&1).unwrap();

        assert_eq!(acct.available, 10.);
        assert_eq!(acct.held, 0.);
        assert_eq!(acct.total(), 10.);
        assert!(acct.locked);
    }
    #[test]
    fn test_chargeback_locked_acct() {
        let records = vec![
            StringRecord::from(vec!["deposit", "1", "1", "10.00"]),
            StringRecord::from(vec!["deposit", "1", "2", "5.00"]),
            StringRecord::from(vec!["dispute", "1", "1"]),
            StringRecord::from(vec!["deposit", "1", "3", "5.00"]),
            StringRecord::from(vec!["chargeback", "1", "1"]),
            StringRecord::from(vec!["deposit", "1", "4", "10.00"]),
            StringRecord::from(vec!["deposit", "1", "5", "10.00"]),
            StringRecord::from(vec!["deposit", "1", "6", "10.00"]),
            StringRecord::from(vec!["withdrawal", "1", "7", "10.00"]),
        ];

        let accounts = super::Accounts::from_iter(records.into_iter().map(Ok)).unwrap();

        let acct = accounts.get(&1).unwrap();

        assert_eq!(acct.available, 10.);
        assert_eq!(acct.held, 0.);
        assert_eq!(acct.total(), 10.);
        assert!(acct.locked);
    }
}
