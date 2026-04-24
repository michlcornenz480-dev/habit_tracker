# Project Title

Habit Tracker – A Soroban Smart Contract for Habit Completion Staking on Stellar

## Project Vision

This project enables users to create habit challenges with stake-based accountability on Stellar. Participants stake tokens to join a habit, check in daily, and receive their stake back upon successful completion. The contract enforces accountability through on-chain logic.

---

## Description

A Soroban smart contract dApp that allows users to create habit challenges, stake tokens to join, track daily check-ins, and resolve habits to reward compliant participants. Built on Stellar Testnet using Soroban.

---

## Features

### 1. Habit Creation
- Admin creates a habit challenge with a name, stake amount, and duration
- Habit is tracked on-chain with unique ID

### 2. Stake to Join
- Users stake a specified amount to join a habit challenge
- Stake is recorded per participant

### 3. Daily Check-ins
- Participants check in daily to record progress
- Check-in count tracked per user per habit

### 4. Habit Resolution
- Admin resolves habit after duration ends
- Compliant participants (met check-in requirement) receive stake back

### 5. On-chain Transparency
- All habits, participants, and check-ins stored permanently on Stellar
- Anyone can query habit status and participant records

---

## Contract Functions

- `create_habit(habit_id, name, stake_amount, duration_days)` – Admin creates a habit
- `join_habit(habit_id, user)` – User stakes to join a habit
- `check_in(habit_id, user)` – User records a check-in
- `resolve_habit(habit_id)` – Admin resolves and returns stake to compliant users
- `get_habit(habit_id)` – Returns habit details

---

## Contract

- **Network**: Stellar Testnet
- **Contract ID**: [CC7KJP4DGDRQICXVPJKOYW5CU6NNL33AKMCOZXXUNWICUMPJWTQ3MWQY](https://stellar.expert/explorer/testnet/tx/700fecdf96f89a7f9d594e31daa94c8354a55aec867b8d5658eb069d2eb7de09)

![screenshot](https://i.ibb.co/tpkwxLJj/image.png)

---

## Future Scopes

### 1. Frontend dApp
- Build a React or plain HTML/JS web interface for easier interaction

### 2. Partial Compliance
- Support proportional stake return based on check-in percentage

### 3. Social Habits
- Allow groups to create shared habit challenges with group staking

### 4. Reputation System
- Track historical completion rates as on-chain reputation scores

### 5. Multi-token Support
- Support custom Stellar tokens (Soroban Token) alongside native XLM

### 6. Penalty
- Redistribute non-compliant users' stakes to compliant participants or a community pool

---

## Profile

- **Name:** michlcornenz480