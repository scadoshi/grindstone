# Algorithms & Data Structures Learning - Overview

## REPOSITORY PURPOSE

This repository is a personal learning project for mastering algorithms and data structures through hands-on problem-solving. The focus is building pattern recognition, understanding recurrence relations, and developing fluency with classic techniques through practical implementation.

---

## LEARNING OBJECTIVES

1. **Master Core Patterns**
   - Two pointers, sliding window, prefix/suffix arrays
   - HashMap/HashSet for O(1) lookups
   - BFS/DFS graph traversal
   - Dynamic programming (1D, 2D, string, state tracking)
   - Binary search and binary search trees
   - Greedy algorithms and interval scheduling
   - Backtracking and recursion
   - Bit manipulation
   - Linked list manipulation

2. **Develop DP Recurrence Recognition**
   - Identify subproblem structure
   - Build recurrence relations from problem descriptions
   - Apply known patterns to new domains
   - Understand state transitions and base cases

3. **Code Quality Under Time Pressure**
   - Write clean, idiomatic Rust
   - Balance simplicity with correctness
   - Communicate approach clearly
   - Handle edge cases systematically
   - Avoid over-engineering

---

## SKILL LEVEL

### Strengths

**Rust Expertise:**
- 1+ year intensive Rust development
- Production systems: Zwipe (full-stack Axum + Dioxus), CLI tools
- Async/tokio, type systems, generics, trait-based polymorphism
- Error handling, ownership/borrowing, production-quality code

**Algorithmic Foundation:**
- Advent of Code practice (multiple years)
- Graph algorithms: BFS, DFS (transfer well from AoC)
- Problem-solving mindset from building production systems
- Systems thinking and domain-driven design background

### Gaps (Initial Assessment)

**Before Learning:**
- Limited exposure to classic DP patterns
- Unfamiliar with optimization techniques
- Tendency to over-engineer solutions under time pressure

**After 57+ Problems:**
- ✅ DP patterns mastered (11 problems → intuitive recognition)
- ✅ Pattern recognition strong across all domains
- ✅ Can implement recurrences once structure is clear
- ⚠️ Still developing recurrence discovery from scratch
- ⚠️ Working on simplicity bias (resist over-engineering)

---

## PROBLEM COVERAGE

**Target:** Master 30+ fundamental problems
**Current:** 57 problems completed (190% of target)

### By Category
- **Arrays & Hashing:** 7 problems
- **Two Pointers:** 5 problems
- **Binary Search:** 2 problems
- **Sliding Window:** 1 problem
- **Trees:** 11 problems
- **Graphs:** 2 problems
- **Dynamic Programming:** 12 problems (breakthrough area)
- **Linked Lists:** 4 problems
- **Strings & Patterns:** 6 problems
- **Bit Manipulation:** 2 problems
- **Greedy:** 2 problems
- **Backtracking:** 2 problems
- **Other patterns:** 2 problems

---

## KEY LEARNING INSIGHTS

### DP Breakthrough
- 2D grid visualization made "think backwards" click
- Once pattern is understood, implementation is straightforward
- Pattern vocabulary builds through repetition, not innate genius
- Can apply known patterns to new domains (e.g., Coin Change → Perfect Squares)

### Rust-Specific Learnings
- Borrow checker makes certain "standard" algorithms awkward
- Simple approaches (Vec conversion) often better than fighting ownership
- String slices preferred over Vec<char> for substring operations
- Dummy head pattern powerful for linked list manipulation

### Problem-Solving Habits
- Simplicity bias > clever optimizations (especially under pressure)
- Data structures should stay close to problem domain
- Functional approaches (fold, iterators, map) align with Rust idioms
- Over-engineering is a pattern to watch for when stressed

---

## LEARNING RESOURCES

- **Primary Source:** LeetCode (mix of easy/medium difficulty)
- **Approach:** Solve problems, refactor, learn patterns, apply to new domains
- **Tracking:** Detailed notes on insights and breakthroughs per problem
