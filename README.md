# Concert Tickets (CSES) — Rust Solution

## Problem
Each customer requests the most expensive ticket they can afford. Once a ticket is sold, it cannot be reused.

---

## Solution Approach

This project implements two approaches:

### 1. Balanced Binary Search Tree (Optimal)
- Data Structure: `BTreeMap`
- Time Complexity: **O((n + m) log n)**
- Idea: Always find the largest ticket ≤ customer price using ordered map.

### 2. Brute Force (Baseline)
- Time Complexity: **O(n × m)**
- Used only for comparison and testing correctness.

---

## Features
- ✔ CSES-accepted solution
- ✔ Balanced BST (BTreeMap)
- ✔ Brute-force reference solution
- ✔ Unit tests
- ✔ Criterion benchmarks

---

## Input Format