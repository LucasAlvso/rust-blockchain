use sha2::{Digest, Sha256};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::fmt;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Transaction {
    pub from: String,
    pub to: String,
    pub amount: f64,
    pub timestamp: DateTime<Utc>,
}

impl Transaction {
    pub fn new(from: String, to: String, amount: f64) -> Self {
        Transaction {
            from,
            to,
            amount,
            timestamp: Utc::now(),
        }
    }

    pub fn calculate_hash(&self) -> String {
        let data = format!("{}{}{}{}", self.from, self.to, self.amount, self.timestamp);
        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        hex::encode(hasher.finalize())
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Block {
    pub index: u64,
    pub timestamp: DateTime<Utc>,
    pub transactions: Vec<Transaction>,
    pub previous_hash: String,
    pub hash: String,
    pub nonce: u64,
}

impl Block {
    pub fn new(index: u64, transactions: Vec<Transaction>, previous_hash: String) -> Self {
        let mut block = Block {
            index,
            timestamp: Utc::now(),
            transactions,
            previous_hash,
            hash: String::new(),
            nonce: 0,
        };
        block.hash = block.calculate_hash();
        block
    }

    pub fn calculate_hash(&self) -> String {
        let transactions_hash = self.transactions
            .iter()
            .map(|t| t.calculate_hash())
            .collect::<Vec<String>>()
            .join("");
        
        let data = format!(
            "{}{}{}{}{}",
            self.index,
            self.timestamp,
            transactions_hash,
            self.previous_hash,
            self.nonce
        );
        
        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        hex::encode(hasher.finalize())
    }

    pub fn mine_block(&mut self, difficulty: usize) {
        let target = "0".repeat(difficulty);
        
        println!("Mining block {}...", self.index);
        let start_time = std::time::Instant::now();
        
        while &self.hash[..difficulty] != target {
            self.nonce += 1;
            self.hash = self.calculate_hash();
        }
        
        let duration = start_time.elapsed();
        println!(
            "Block {} mined in {:?} with nonce: {} and hash: {}",
            self.index, duration, self.nonce, self.hash
        );
    }
}

impl fmt::Display for Block {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Block #{}\nTimestamp: {}\nPrevious Hash: {}\nHash: {}\nNonce: {}\nTransactions: {}\n",
            self.index,
            self.timestamp,
            self.previous_hash,
            self.hash,
            self.nonce,
            self.transactions.len()
        )
    }
}

fn main() {
    println!("🔗 Simple Blockchain - Transaction System");
    
    // Test transaction creation and hashing
    let tx = Transaction::new(
        "Alice".to_string(),
        "Bob".to_string(),
        50.0,
    );
    
    println!("Transaction created:");
    println!("From: {} -> To: {}", tx.from, tx.to);
    println!("Amount: {}", tx.amount);
    println!("Hash: {}", tx.calculate_hash());
}
