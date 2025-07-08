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

#[derive(Serialize, Deserialize, Debug)]
pub struct Blockchain {
    pub chain: Vec<Block>,
    pub difficulty: usize,
    pub pending_transactions: Vec<Transaction>,
    pub mining_reward: f64,
}

impl Blockchain {
    pub fn new() -> Self {
        let mut blockchain = Blockchain {
            chain: Vec::new(),
            difficulty: 4, // Number of leading zeros required
            pending_transactions: Vec::new(),
            mining_reward: 100.0,
        };
        
        // Create genesis block
        blockchain.create_genesis_block();
        blockchain
    }

    fn create_genesis_block(&mut self) {
        let genesis_transaction = Transaction::new(
            "genesis".to_string(),
            "genesis".to_string(),
            0.0,
        );
        
        let mut genesis_block = Block::new(0, vec![genesis_transaction], "0".to_string());
        genesis_block.mine_block(self.difficulty);
        self.chain.push(genesis_block);
    }

    pub fn get_latest_block(&self) -> &Block {
        self.chain.last().unwrap()
    }

    pub fn add_transaction(&mut self, transaction: Transaction) {
        self.pending_transactions.push(transaction);
    }

    pub fn mine_pending_transactions(&mut self, mining_reward_address: String) {
        // Add mining reward transaction
        let reward_transaction = Transaction::new(
            "system".to_string(),
            mining_reward_address,
            self.mining_reward,
        );
        self.pending_transactions.push(reward_transaction);

        let mut block = Block::new(
            self.chain.len() as u64,
            self.pending_transactions.clone(),
            self.get_latest_block().hash.clone(),
        );

        block.mine_block(self.difficulty);
        self.chain.push(block);
        self.pending_transactions.clear();
    }

    pub fn get_balance(&self, address: &str) -> f64 {
        let mut balance = 0.0;

        for block in &self.chain {
            for transaction in &block.transactions {
                if transaction.from == address {
                    balance -= transaction.amount;
                }
                if transaction.to == address {
                    balance += transaction.amount;
                }
            }
        }

        balance
    }

    pub fn is_chain_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let current_block = &self.chain[i];
            let previous_block = &self.chain[i - 1];

            // Check if current block's hash is valid
            if current_block.hash != current_block.calculate_hash() {
                println!("Invalid hash at block {}", i);
                return false;
            }

            // Check if current block points to previous block
            if current_block.previous_hash != previous_block.hash {
                println!("Invalid previous hash at block {}", i);
                return false;
            }

            // Check if block is properly mined
            let target = "0".repeat(self.difficulty);
            if &current_block.hash[..self.difficulty] != target {
                println!("Block {} not properly mined", i);
                return false;
            }
        }

        true
    }

    pub fn print_blockchain(&self) {
        println!("\n=== BLOCKCHAIN ===");
        for block in &self.chain {
            println!("{}", block);
            for (i, transaction) in block.transactions.iter().enumerate() {
                println!("  Transaction {}: {} -> {} ({})", 
                    i + 1, transaction.from, transaction.to, transaction.amount);
            }
            println!("---");
        }
    }
}

fn main() {
    println!("🔗 Simple Blockchain Implementation in Rust");
    println!("==========================================\n");

    // Create a new blockchain
    let mut blockchain = Blockchain::new();

    println!("Genesis block created!");
    println!("Blockchain valid: {}\n", blockchain.is_chain_valid());

    // Add some transactions
    println!("Adding transactions...");
    blockchain.add_transaction(Transaction::new(
        "Alice".to_string(),
        "Bob".to_string(),
        50.0,
    ));
    blockchain.add_transaction(Transaction::new(
        "Bob".to_string(),
        "Charlie".to_string(),
        25.0,
    ));

    // Mine a block
    println!("\nMining block 1...");
    blockchain.mine_pending_transactions("Miner1".to_string());

    // Add more transactions
    blockchain.add_transaction(Transaction::new(
        "Charlie".to_string(),
        "Alice".to_string(),
        10.0,
    ));
    blockchain.add_transaction(Transaction::new(
        "Alice".to_string(),
        "Bob".to_string(),
        5.0,
    ));

    // Mine another block
    println!("\nMining block 2...");
    blockchain.mine_pending_transactions("Miner2".to_string());

    // Display the blockchain
    blockchain.print_blockchain();

    // Check balances
    println!("\n=== BALANCES ===");
    println!("Alice: {}", blockchain.get_balance("Alice"));
    println!("Bob: {}", blockchain.get_balance("Bob"));
    println!("Charlie: {}", blockchain.get_balance("Charlie"));
    println!("Miner1: {}", blockchain.get_balance("Miner1"));
    println!("Miner2: {}", blockchain.get_balance("Miner2"));

    // Validate the blockchain
    println!("\n=== VALIDATION ===");
    println!("Blockchain valid: {}", blockchain.is_chain_valid());

    // Save blockchain to JSON
    match serde_json::to_string_pretty(&blockchain) {
        Ok(json) => {
            std::fs::write("blockchain.json", json).expect("Unable to write file");
            println!("Blockchain saved to blockchain.json");
        }
        Err(e) => println!("Error serializing blockchain: {}", e),
    }
}
