use sha2::{Digest, Sha256};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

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
