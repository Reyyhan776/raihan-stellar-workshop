# Stellar Memo DApp

**Stellar Memo DApp** - Blockchain-Based Decentralized Memo System

## Project Description

Stellar Memo DApp is a decentralized smart contract solution built on the Stellar blockchain using the Soroban SDK. It provides a secure, immutable platform for managing personal memos directly on the blockchain. The contract ensures that your data is stored transparently and is only manageable through predefined smart contract functions, eliminating reliance on centralized database providers.

The system allows users to create, view, and delete memos, leveraging the efficiency and security of the Stellar network. Each memo is uniquely identified and stored within the contract's instance storage, ensuring data persistence and reliability.

## Project Vision

Our vision is to revolutionize personal productivity in the digital age by:

- **Decentralizing Data**: Moving memo-taking from centralized servers to a global, distributed blockchain.
- **Ensuring Ownership**: Empowering users to have complete control and ownership over their digital thoughts and information.
- **Guaranteeing Immutability**: Providing a permanent, tamper-proof record of memos that cannot be altered or deleted by third parties.
- **Enhancing Privacy**: Leveraging blockchain security to protect personal information from unauthorized access.
- **Building Trustless Systems**: Creating a platform where data integrity is guaranteed by code, not by company promises.

## Key Features

### 1. **Simple Memo Creation**

- Create memos with a single function call using `buat_memo`.
- Specify **Subjek** (Subject) and **Isi** (Content) for each entry.
- Automated ID generation using **Ledger Timestamps** for unique identification.
- Persistent storage on the Stellar blockchain instance.

### 2. **Efficient Data Retrieval**

- Fetch all stored memos in a single call using `ambil_semua`.
- Structured data representation (ID, Subjek, Isi) for seamless frontend integration.
- Quick access to your entire memo collection directly from the ledger.
- Real-time synchronization with the current blockchain state.

### 3. **Secure Deletion**

- Remove specific memos using their unique IDs via `hapus_memo`.
- Permanent removal from the contract's instance storage to optimize space.
- Immediate update of the memo list state after successful deletion.

### 4. **Transparency and Security**

- View all memo activities and storage actions on the Stellar network.
- Blockchain-based verification ensures data remains tamper-proof.
- Immutable records of memo lifecycle (creation to deletion).
- Protected against unauthorized modifications by centralized entities.

### 5. **Stellar Network Integration**

- Leverages the high speed and near-zero cost of the Stellar network.
- Built using the modern **Soroban Smart Contract SDK** and **Rust**.
- Scalable architecture designed for growing digital memo collections.

## Contract Details

- **Contract ID**: `CBLU4IUASQ4WUMOXBFLZRSBBLILGOH33GS4LUPKFBCCCMJCDQNMF7G2M`
- **Network**: Stellar Testnet

![alt text](screenshot.png)

## Future Scope

### Short-Term Enhancements
1. **Memo Encryption**: Support for end-to-end encryption of content for enhanced privacy.
2. **Category Management**: Add tags and categories to organize memos efficiently.
3. **Rich Text Support**: Support for Markdown and formatted content.

### Long-Term Vision
4. **Collaborative Memos**: Multi-signature requirements for shared or collaborative access.
5. **Cross-Chain Synchronization**: Extend memo storage capabilities to multiple blockchain networks.
6. **Decentralized UI Hosting**: Host the frontend on IPFS for a fully censorship-resistant experience.

---

## Technical Requirements

- **Soroban SDK** (Latest Version)
- **Rust Programming Language** (Edition 2021)
- **Stellar CLI** (for Deployment and Interaction)

## Getting Started

Deploy the smart contract to Stellar's Testnet and interact with it using the three main functions:

- `buat_memo(subjek: String, isi: String)` - Create a new memo.
- `ambil_semua()` - Retrieve all stored memos from the contract.
- `hapus_memo(id_target: u64)` - Remove a specific memo by its unique ID.

---

**Stellar Memo DApp** - Securing Your Thoughts on the Blockchain
