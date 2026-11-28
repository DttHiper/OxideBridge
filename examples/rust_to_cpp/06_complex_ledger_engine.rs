use std::collections::HashMap;

enum TxKind {
    Deposit,
    Withdraw,
}

struct Account {
    owner: String,
    balance: f64,
    tx_count: i32,
}

impl Account {
    fn new(owner: String, balance: f64) -> Self {
        Self {
            owner,
            balance,
            tx_count: 0,
        }
    }

    fn apply(&mut self, kind: TxKind, amount: f64) -> bool {
        match kind {
            TxKind::Deposit => {
                self.balance += amount;
                self.tx_count += 1;
                return true;
            }
            TxKind::Withdraw => {
                if self.balance >= amount {
                    self.balance -= amount;
                    self.tx_count += 1;
                    return true;
                }
                return false;
            }
        }
    }
}

struct Ledger {
    accounts: Vec<Account>,
    index_by_owner: HashMap<String, usize>,
    history: Vec<f64>,
}

impl Ledger {
    fn new() -> Self {
        Self {
            accounts: Vec::new(),
            index_by_owner: HashMap::new(),
            history: Vec::new(),
        }
    }

    fn open_account(&mut self, owner: String, initial: f64) {
        let idx: usize = self.accounts.len();
        self.index_by_owner.insert(owner.clone(), idx);
        self.accounts.push(Account::new(owner, initial));
    }

    fn record(&mut self, owner: String, kind: TxKind, amount: f64) -> bool {
        if let Some(idx) = self.index_by_owner.get(&owner) {
            let ok: bool = self.accounts[*idx].apply(kind, amount);
            if ok {
                self.history.push(amount);
            }
            return ok;
        }
        false
    }

    fn get_balance(&self, owner: String) -> Option<f64> {
        if let Some(idx) = self.index_by_owner.get(&owner) {
            return Some(self.accounts[*idx].balance);
        }
        None
    }

    fn print_summary(&self) {
        let mut total: f64 = 0.0;
        for acc in &self.accounts {
            println!("Account {} | balance = {:.2} | tx = {}", acc.owner, acc.balance, acc.tx_count);
            total += acc.balance;
        }
        println!("Total balance across {} accounts = {:.2}", self.accounts.len(), total);

        if self.history.is_empty() {
            return;
        }
        let n: f64 = self.history.len() as f64;
        let mut sum: f64 = 0.0;
        let mut min_v: f64 = self.history[0];
        let mut max_v: f64 = self.history[0];
        for &v in &self.history {
            sum += v;
            min_v = min_v.min(v);
            max_v = max_v.max(v);
        }
        let mean: f64 = sum / n;
        let mut var_sum: f64 = 0.0;
        for &v in &self.history {
            let diff: f64 = v - mean;
            var_sum += diff * diff;
        }
        let std_dev: f64 = (var_sum / n).sqrt();
        println!(
            "Tx stats: count={}, mean={:.2}, min={:.2}, max={:.2}, stddev={:.2}",
            self.history.len(),
            mean,
            min_v,
            max_v,
            std_dev
        );
    }
}

fn main() {
    let mut ledger: Ledger = Ledger::new();
    ledger.open_account(String::from("Alice"), 1000.0);
    ledger.open_account(String::from("Bob"), 500.0);
    ledger.open_account(String::from("Charlie"), 250.0);

    println!("Alice deposit 250: {}", ledger.record(String::from("Alice"), TxKind::Deposit, 250.0));
    println!("Bob withdraw 120: {}", ledger.record(String::from("Bob"), TxKind::Withdraw, 120.0));
    println!("Charlie withdraw 400: {}", ledger.record(String::from("Charlie"), TxKind::Withdraw, 400.0));
    println!("Charlie deposit 150: {}", ledger.record(String::from("Charlie"), TxKind::Deposit, 150.0));
    println!("Unknown deposit: {}", ledger.record(String::from("Eve"), TxKind::Deposit, 50.0));

    let bob_bal: f64 = ledger.get_balance(String::from("Bob")).unwrap_or(0.0);
    let eve_bal: f64 = ledger.get_balance(String::from("Eve")).unwrap_or(-1.0);
    println!("Lookup Bob={:.2}, Eve={:.2}", bob_bal, eve_bal);

    ledger.print_summary();
}
