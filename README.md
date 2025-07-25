# Simple Blockchain Implementation in Rust

A basic blockchain implementation written in Rust that demonstrates the core concepts of blockchain technology including transactions, blocks, proof-of-work mining, and chain validation.

## Features

- **Transaction System**: Create and hash transactions between addresses
- **Block Structure**: Blocks contain multiple transactions with cryptographic linking
- **Proof-of-Work Mining**: Configurable difficulty mining algorithm
- **Chain Validation**: Comprehensive blockchain integrity verification
- **Balance Calculation**: Track account balances across the entire chain
- **JSON Serialization**: Export blockchain data to JSON format

## Core Components

### Transaction
- From/To addresses
- Amount transfer
- Timestamp
- SHA256 hash calculation

### Block
- Index and timestamp
- Transaction collection
- Previous block hash (chain linking)
- Proof-of-work nonce
- Block hash calculation

### Blockchain
- Chain of blocks
- Pending transaction pool
- Mining reward system
- Validation algorithms
- Balance tracking

## Usage

### Running the Demo

```bash
cargo run
```

This will:
1. Create a genesis block
2. Add sample transactions between Alice, Bob, and Charlie
3. Mine blocks with proof-of-work
4. Display the complete blockchain
5. Show account balances
6. Validate chain integrity
7. Export to `blockchain.json`

### Building

```bash
cargo build --release
```

## Technical Details

### Mining Algorithm
- Uses SHA256 hashing
- Configurable difficulty (default: 4 leading zeros)
- Nonce-based proof-of-work
- Mining time tracking

### Security Features
- Cryptographic block linking
- Transaction integrity verification
- Chain validation
- Tamper detection

### Dependencies
- `sha2`: Cryptographic hashing
- `serde`: Serialization framework
- `chrono`: Timestamp handling
- `hex`: Hexadecimal encoding

## Example Output

```
🔗 Simple Blockchain Implementation in Rust
==========================================

Genesis block created!
Blockchain valid: true

Adding transactions...

Mining block 1...
Block 1 mined in 45.2ms with nonce: 12847 and hash: 0000a1b2c3d4...

=== BLOCKCHAIN ===
Block #0
Timestamp: 2025-07-22T15:20:00.123Z
Previous Hash: 0
Hash: 0000f1e2d3c4b5a6...
Nonce: 8432
Transactions: 1
  Transaction 1: genesis -> genesis (0)

=== BALANCES ===
Alice: 45
Bob: 30
Charlie: -15
Miner1: 100
Miner2: 100
```

## Educational Purpose

This implementation is designed for learning blockchain fundamentals:
- How transactions are structured and hashed
- How blocks link together to form a chain
- How proof-of-work mining secures the network
- How balance calculation works across the chain
- How blockchain validation ensures integrity

## Limitations

This is a simplified educational implementation and lacks:
- Network/P2P functionality
- Digital signatures
- UTXO model
- Advanced consensus mechanisms
- Persistence layer
- Transaction fees

## License

MIT License - Feel free to use for educational purposes.
