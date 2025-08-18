# 🗳️ Solana Voting Program

A decentralized voting application built on the **Solana blockchain** using the [Anchor framework](https://www.anchor-lang.com/).  
This program allows users to **create polls**, **register candidates**, and **cast votes** in a secure and transparent way.

---

## 📜 Overview

The program supports:

- **Poll creation** with title, description, start, and end dates.
- **Candidate registration** for specific polls.
- **Voting** for registered candidates in an active poll.

All actions are verified on-chain, ensuring:

- **Transparency** – votes and candidates are immutable once recorded.
- **Fairness** – no double-voting, and votes are counted only within the poll duration.

---

## ⚙️ Program Structure

```plaintext
src/
 ├─ errors/         # Custom error definitions
 ├─ instructions/   # Business logic for each instruction
 ├─ states/         # Account data structures for polls, candidates, votes
 └─ lib.rs          # Program entry point
```

## 🛠️ Building & Deploying

### 1. Install Prerequisites

- Solana CLI
- Anchor CLI
- Rust (latest stable)
- Quick setup (https://solana.com/docs/intro/installation)

### 2. Clone Repository

```
git clone https://github.com/ap211unitech/solana-voting.git
cd solana-voting
```

### 3. Build Program

```
anchor build
```

### 4. Running Tests

```
anchor test
```

## 📄 License

MIT License © 2025 Arjun Porwal
