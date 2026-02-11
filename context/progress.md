# Learning Progress Tracker

## CURRENT STATUS (End of Session 9 - 2026-02-02 Evening)

- **57 problems completed (190% of 30-problem target)**
- **Patterns mastered:** HashMap, two pointers, sliding window, prefix/suffix, Kadane's, BFS/DFS, DP (1D/2D/string/state tracking, unbounded knapsack), binary search, BST, linked list manipulation, tree recursion, iterative DFS with stack, greedy, interval merging, backtracking/recursion, overflow handling, bit manipulation (XOR), array reversal
- **Strongest areas:** BFS/DFS, tree recursion, **2D grid DP** (breakthrough!), array patterns, binary search, two-pointer patterns, string manipulation, unbounded knapsack DP
- **DP progression:** Started with 3 problems → 12 DP problems completed (400% increase!)
- **Codebase quality:** Optimized string handling across 20+ files (Vec<char> → string slices)
- **Learning readiness:** DP pattern recognition strong, can implement recurrences fluently, still developing independent recurrence discovery

---

## PROBLEMS COMPLETED

### Session 1 - 2026-01-21 (Arrays/Hashing/Pointers) - 10 problems:
1. ✅ Two Sum (LC 1) - HashMap pattern, O(n)
2. ✅ Best Time to Buy/Sell Stock (LC 121) - Track running minimum
3. ✅ Contains Duplicate (LC 217) - HashSet
4. ✅ Valid Anagram (LC 242) - Frequency counting
5. ✅ Longest Substring Without Repeating Characters (LC 3) - Sliding window
6. ✅ 3Sum (LC 15) - Two pointers + duplicate handling
7. ✅ Group Anagrams (LC 49) - HashMap with sorted key
8. ✅ Product of Array Except Self (LC 238) - Prefix/suffix arrays
9. ✅ Container With Most Water (LC 11) - Two pointers
10. ✅ Maximum Subarray (LC 53) - Kadane's algorithm

### Session 2 - 2026-01-22 Morning (Trees/DP/Graphs) - 5 problems:
11. ✅ Binary Tree Level Order Traversal (LC 102) - BFS with level tracking
12. ✅ Climbing Stairs (LC 70) - DP introduction (Fibonacci recurrence)
13. ✅ House Robber (LC 198) - DP state transitions
14. ✅ Coin Change (LC 322) - Unbounded knapsack DP
15. ✅ Number of Islands (LC 200) - BFS grid traversal

### Session 3 - 2026-01-22 Evening (Binary Search/BST) - 2 problems:
16. ✅ Binary Search (LC 704) - Classic binary search pattern, handling underflow edge cases
17. ✅ Validate Binary Search Tree (LC 98) - BST validation with min/max bounds propagation


### Session 4 - 2026-01-23 (Trees & Linked Lists) - 4 problems:
18. ✅ Invert Binary Tree (LC 226) - BFS tree inversion, learned .take() for Option manipulation
19. ✅ Merge Two Sorted Lists (LC 21) - Dummy head pattern for linked lists, self-referential structs
20. ✅ Symmetric Tree (LC 101) - Mirror recursion pattern (left↔right cross-checking)
21. ✅ Maximum Depth of Binary Tree (LC 104) - Pure recursion, depth calculation

### Session 5 - 2026-01-25 (Binary Trees + DP BREAKTHROUGH!) - 11 problems:

**Binary Trees (5 problems):**
22. ✅ Diameter of Binary Tree (LC 543) - Iterative DFS with explicit stack, post-order traversal simulation
23. ✅ Univalued Binary Tree (LC 965) - Recursive validation
24. ✅ Path Sum (LC 112) - DFS path tracking with sum
25. ✅ Path Sum II (LC 113) - Collect all root-to-leaf paths matching target
26. ✅ Path Sum III (LC 437) - Count all downward paths summing to target (any start node)

### Session 6 - 2026-01-26 (String DP + Greedy + Two Pointers) - 4 problems + optimization:

**Problems Completed:**
33. ✅ Word Break (LC 139) - String DP with HashSet, O(n³) complexity accepted
   - Initial approach: BFS exploration (inefficient, re-exploring subproblems)
   - DP insight: `dp[i] = true if ∃j where dp[j]=true AND s[j:i] in dict`
   - Key learning: Empty string seed (dp[0]=true) enables whole recurrence
   - Implementation clarity: Once recurrence pattern explained, nailed it immediately

34. ✅ Longest Common Subsequence (LC 1143) - 2D string DP, (m+1)×(n+1) grid
   - Key insight: `dp[r][c]` = LCS length using first r chars of text1, first c chars of text2
   - Grid is (m+1)×(n+1) to include empty string (automatic 0 seeding)
   - **Diagonal breakthrough:** When chars match, take diagonal+1 because diagonal represents "state before both characters"
   - Recurrence: match → diagonal+1, no match → max(left, top)
   - Understanding why diagonal: It's the LCS before we saw either current character

35. ✅ Jump Game (LC 55) - DP solution O(n²), learned greedy optimization
   - Implemented DP approach: `dp[i] = any previous position can jump to i`
   - **Optimization lesson:** DP works but greedy is O(n) - track `max_reach` instead of all positions
   - Alternative approaches exist for better complexity
   - **Pattern recognition vs creativity:** These are learned patterns, not innate genius

36. ✅ Merge Intervals (LC 56) - Sort + greedy merge, O(n log n)
   - Sort by start time enables adjacent overlap checking
   - Merge logic: if `curr[1] >= next[0]`, extend end to `max(curr[1], next[1])`
   - Don't forget to push final interval after loop

37. ✅ Move Zeroes (LC 283) - Two-pointer swap, O(n)
   - Initial approach: `remove()` and `push()` (works but O(n²))
   - Optimal: two pointers - `write` tracks where to place non-zeros, `read` scans
   - Swap non-zeros forward, zeros naturally move backward
   - Single pass, O(n) time, O(1) space

**Major Codebase Optimization:**
- **Issue discovered:** Everywhere collecting String → Vec<char> unnecessarily
- **Root cause:** Mistaken belief Rust strings can't be indexed (they can via slices!)
- **Fix:** Replaced `chars().collect::<Vec<char>>()` with string slices `&s[j..i]`
- **Impact:** Applied to 20+ files across easy/ and medium/ directories
- **Performance:** Significant speedup from avoiding allocations
- **Lesson:** String slices for substring access, Vec<char> only when need to mutate/reorder

**Major Refactor:**
- Created `utils::tree_node` module - eliminated duplicate TreeNode definitions across 13 files
- Implemented `TreeNode::from_nums()` for building trees from `Vec<Option<i32>>` (BFS construction)
- Net -107 lines of code (removed duplication)

**DP Problems (6 problems - THE BREAKTHROUGH SESSION):**
27. ✅ Unique Paths (LC 62) - **PATTERN CLICKED!** 2D grid DP introduction, visual "think backwards"
28. ✅ Unique Paths II (LC 63) - 2D grid DP with obstacles, edge initialization with breaks
29. ✅ Minimum Path Sum (LC 64) - Changed from counting to optimizing (min path cost)
30. ✅ Decode Ways (LC 91) - String DP with edge cases, recurrence like Climbing Stairs
31. ✅ Min Cost Climbing Stairs (LC 746) - 1D DP reinforcement, cost accumulation
32. ✅ Maximum Product Subarray (LC 152) - **State tracking DP** (track both max AND min due to negatives)

### Session 8 - 2026-02-02 (Medium String Manipulation) - 3 problems:

38. ✅ Letter Combinations of a Phone Number (LC 17) - Backtracking/iterative combinations
   - Iterative approach: build combinations level by level
   - Used `move` closure to capture strings properly
   - Removed inner collect in flat_map for cleaner iteration
   - Pattern: Cartesian product generation without recursion

39. ✅ Reverse Integer (LC 7) - Overflow handling with checked arithmetic
   - Used `checked_mul(10).and_then(|y| y.checked_add(x % 10))` for safe math
   - Returns 0 on overflow (per problem requirements)
   - Extract digits with `x % 10`, shift with `x /= 10`

40. ✅ String to Integer (atoi) (LC 8) - String parsing with saturation
   - Handle leading whitespace with `trim()`
   - Parse optional sign on first character
   - Use `saturating_mul(10).saturating_add(d)` to clamp to i32 range
   - Break on first non-digit character

---

## PATTERNS MASTERED

- HashMap for O(1) lookups
- Two pointers (moving from ends, skipping duplicates)
- Sliding window (expanding/shrinking with HashSet)
- Prefix/suffix accumulation
- Kadane's algorithm (running max/min tracking)
- BFS level-order traversal (capture queue.len() per level)
- DP "think backwards" approach (base cases + recurrence relations)
- **2D grid DP** - initialize edges, fill with recurrence (counting/optimizing)
- **String DP** - apply DP patterns to character sequences (Decode Ways)
- **State tracking DP** - track multiple states simultaneously (max AND min for products)
- **Variable lookback DP** - look back all previous elements (LIS pattern)
- Grid BFS with visited tracking
- Binary search with edge case handling
- BST validation with bounds propagation
- Linked list dummy head pattern
- Tree mirror recursion
- Iterative DFS with explicit stack (post-order simulation)
- Iterative backtracking/combinations (Cartesian product generation)
- Overflow handling with checked arithmetic (`checked_mul`, `checked_add`)
- Saturation arithmetic (`saturating_mul`, `saturating_add`) for clamping

---

## KEY STRUGGLES & BREAKTHROUGHS

### DP Recognition - Session 5 BREAKTHROUGH (2026-01-25)
**Previous Struggles (Sessions 1-4):**
- Initially approached Climbing Stairs with exhaustive BFS path enumeration (AoC habit)
- Struggled to see recurrence relations naturally - thinks "forward" (simulate all paths) instead of "backward" (what leads to current state)
- Coin Change "feels bad" - logic works but mental model still shaky
- Longest Increasing Subsequence attempted but abandoned - frustration with pattern recognition

**THE BREAKTHROUGH - Unique Paths:**
- **2D grid visualization made DP "click"** - seeing paths accumulate visually
- **"Think backwards" finally internalized**: "How many ways to reach (r,c)? Sum of ways to reach cells that lead here!"
- After Unique Paths clicked, rapid progression through 5 more DP problems in succession

**Session 5 Breakthroughs:**
1. **Unique Paths** - Pattern clicked, 2D DP felt intuitive
2. **Unique Paths II** - Added obstacle handling, edge initialization with early breaks
3. **Minimum Path Sum** - Realized same framework works for optimization (min) not just counting
4. **Decode Ways** - String DP: struggled initially with recurrence structure, breakthrough when realized it's "extend previous counts, not add literal 1s"
5. **Min Cost Climbing Stairs** - Quick reinforcement, nailed it immediately
6. **Maximum Product Subarray** - State tracking (max AND min) pattern learned

**Key Insight from Decode Ways:**
- Initial bug: `dp[i] += 1` (wrong - adding literal counts)
- Fixed: `dp[i] += dp[i-1]` (correct - extending accumulated ways from previous state)
- This crystallized the "backwards thinking" - you're not creating new paths, you're counting existing paths that reach this state

**Status:** DP gap CLOSED - 9 DP problems completed, pattern recognition solid, confidence high

### BFS Level Tracking
**Struggles:**
- Binary Tree Level Order: struggled with knowing when to increment depth
- Tried incrementing after every node (wrong), tried tracking with HashMap (over-complicated)

**Breakthrough:** Capture `queue.len()` at start of each level, process exactly that many nodes before incrementing depth

### Over-Engineering Tendency
**Issue:** Number of Islands built full Point struct with movement methods - clean but slower

**Learning:** Balance "production-quality abstractions" with "speed and simplicity" - simplified to tuples after realizing the overhead

### Performance Issues
**Issue:** Number of Islands initially slow - wasn't filtering visited nodes before adding to queue

**Fix:** Check `!checked.contains(&point)` before extending queue

### Edge Cases
**Issue:** Maximum Subarray initialized max=0, failed on all-negative arrays

**Fix:** Initialize max=nums[0] or i32::MIN

### Pointer Visualization
**Issue:** 3Sum duplicate skipping still feels "screwy" - works but hard to visualize

**Status:** Understands logic but doesn't love pointer problems

### Binary Search & Rust Safety
**Issue:** Binary Search initially had underflow issues with `usize` arithmetic (`r = mid - 1` when mid=0)

**Over-engineering:** Excessive checked arithmetic for production safety

**Learning:** Simpler pattern - empty check upfront prevents underflow. Balance needed: production Rust safety habits vs clean, fast solutions

### BST Validation
**Issue:** Initially tried to pass `None` for bounds when recursing, breaking constraint propagation

**Breakthrough:**
- Min/max bounds must propagate down the tree, only tighten on one side
- Left subtree: keep `min`, update `max` to current node
- Right subtree: update `min` to current node, keep `max`

### Linked Lists - Session 4 (2026-01-23)
**Struggles:**
- Self-referential structs in Rust (Box<ListNode>) difficult to mutate
- Initially tried to traverse to leaf repeatedly (inefficient)

**Breakthroughs:**
- **Dummy head pattern** - gives concrete starting point, avoids awkward None handling
- **Option.take()** - moves Option value out, leaves None behind (cleaner than manual swapping)
- Tail tracking with mutable reference - advance tail pointer as list builds

### Tree Recursion Confidence
**Status:** Recursive tree problems feeling natural
- Symmetric Tree mirror pattern clicked quickly
- Maximum Depth pure recursion felt intuitive
- Invert Binary Tree straightforward with BFS

### Focus Shift - Session 4
**Issue:** Avoided DP (biggest gap) to build tree/list confidence

**Impact:** Good for morale but not optimal for learning strategy - DP remained critical gap

### Iterative DFS with Explicit Stack - Session 5 (2026-01-25)
**Context:** Diameter of Binary Tree had a clever iterative solution using enum-based state machine

**Pattern Learned:**
```rust
enum Step { Visit(node), Calculate }
stack.push(Calculate)    // Process AFTER children (post-order)
stack.push(Visit(right)) // Process right second
stack.push(Visit(left))  // Process left first (LIFO)
```

**Why it works:**
- Simulates recursive post-order traversal with explicit stack
- `heights` vec is perfectly synchronized because children always process before parents
- Step::Calculate knows both children already computed their heights

**Understanding gap:** Initially didn't understand why the heights stack worked
**Breakthrough:** Realized post-order guarantee means children push heights before parent pops them

### Word Break Pattern Recognition - Session 6 (2026-01-26)
**Initial Approach:**
- BFS exploration of all possible substring breaks
- Inefficient because re-explores same subproblems multiple times
- Worked but felt slow and inelegant

**DP Breakthrough:**
- Once recurrence pattern explained: `dp[i] = true if ∃j where dp[j]=true AND s[j:i] in dict`
- Immediately understood the logic and nailed implementation
- Key insight: **Empty string seed (dp[0]=true) is foundation** - enables first position check
- Clarity on why: `dp[0]` means "can I represent empty prefix?" = trivially YES

**Status:** DP pattern recognition now strong - immediately grasps recurrence once structure is clear

### String Slicing Optimization - Session 6 (2026-01-26)
**Discovery:**
- After Word Break solution, realized every file collected `String → Vec<char>` unnecessarily
- Mistaken belief: "Can't index Rust strings, so need Vec<char>"
- Reality: String slices `&s[j..i]` work perfectly for substring access

**Investigation:**
- User ran `rg "Vec<char>" src/` and found 20+ instances
- Applied string slices across `/easy` and `/medium` directories
- Committed optimization

**Performance Impact:**
- Eliminated unnecessary allocations
- Word Break now uses `&s[j..i]` for dict lookups
- Significant speedup from avoiding Vec allocation + iteration per lookup

**Lesson Learned:**
- String slices for read-only substring operations
- Vec<char> only when mutation/reordering needed
- Rust strings are indexable via slices (byte safety handled by compiler)

### LCS Diagonal Pattern - Session 6 Evening (2026-01-26)
**Question:** "Why do we take the diagonal when characters match?"

**Breakthrough:**
- `dp[r-1][c-1]` (diagonal) = "LCS before we looked at either current character"
- When both characters match, we want to **include both** in the LCS
- Taking diagonal + 1 = "previous LCS state + this new matching pair"
- Left/top pointers skip one character, but matching chars should be included together

**Concrete Example:**
- Comparing "abc" vs "ac" at position [3][2]
- `dp[2][1]` = LCS of "ab" and "a" = 1 (just "a")
- Both current chars are 'c' (match!)
- Result: LCS of "abc" and "ac" = previous LCS + 'c' = "ac" (length 2)

**Status:** 2D string DP now mastered

### Pattern Recognition vs Creativity - Session 6 Evening (2026-01-26)
**Context:** Jump Game greedy optimization felt "ingenious" - worried about not seeing it independently

**Key Insight:**
- These "clever" solutions are **learned patterns**, not invented on the spot
- Nobody invents greedy Jump Game from scratch - they've seen it before or learned the pattern
- Good approach: solve correctly first, then learn optimizations
- Pattern vocabulary is built through repetition (3 DP → 11 DP in one week = rapid learning)
- Even experienced engineers look up algorithms regularly - this is a **learned skill**, not innate intelligence

**Takeaway:** Building pattern vocabulary through repetition is the path to fluency

### Chess Knight Shortest Path Problem (2026-01-27)
**Context:** Custom problem applying BFS graph traversal

**Approach:**
- Pattern recognition: Identified BFS as correct approach for shortest path
- Algorithm design: Core logic was 100% correct
- Communication: Articulated trade-offs clearly (BFS vs DFS, mentioned DP alternative)

**Key Insights:**
- **Over-engineering tendency:** Initially converted chess notation to numeric coords unnecessarily
  - Added complexity that created bugs
  - Better approach: keep data representation simple (ChessPoint with Col/Row types)
  - Root cause: impulse to build "proper" abstractions under time pressure
- **Learning:** Data structures should stay close to problem domain
- **Post-work:** Built clean working solution in ~1 hour after, confirming understanding was solid

**Takeaway:** Reinforced importance of simplicity bias and keeping abstractions minimal until necessary

---</thinking>

## KEY INSIGHTS

**Problem-Solving Strengths:**
- **EXCEEDED TARGET:** 40/30 problems completed (133%)
- Strong at implementation once pattern is understood
- **DP BREAKTHROUGH:** Visual 2D grid problems (Unique Paths) made "think backwards" click
- After initial pattern recognition, can rapidly solve similar problems (6 DP in one session, 11 total DP problems)
- BFS/DFS from AoC transfers well to trees/graphs
- Prefers functional Rust patterns (fold, iterators)
- Dummy head pattern for linked lists is powerful and reusable
- Tree recursion leverages AoC strength effectively
- **2D grid DP is most intuitive entry point** for learning DP (better than 1D for visualization)
- Pattern progression works: master one variation (Unique Paths) → apply to similar (Unique Paths II, Min Path Sum, LCS)
- Iterative DFS with explicit stack enables complex post-order operations without recursion limits
- **Two-pointer patterns:** Move Zeroes swap approach, understanding read/write pointer separation
- **Greedy algorithms:** Sort-then-process enables efficient solutions (Merge Intervals)
- **Pattern recognition is learned, not innate** - DP clicked after repetition, not instant genius

**DP Recurrence Recognition Gap (Session 9):**
- ✅ **Can implement recurrences once explained** - Perfect Squares proved understanding once structure clarified
- ❌ **Struggles to discover recurrence independently** - Took guidance to see: `dp[i] = 1 + min(dp[i-j²])`
- ✅ **Can apply known patterns to new domains** - Same Coin Change logic works for Perfect Squares
- **Pattern:** Once recurrence is pointed out, logic is sound and implementation straightforward
- **Need:** More practice at "what is the subproblem here?" to discover recurrences independently
- **Advantage:** Functional approach (fold, map, min) makes implementation clean once recurrence is known

**Problem-Solving Under Pressure (2026-01-27):**
- ✅ **Pattern recognition works** - immediately identified BFS approach for chess knight problem
- ✅ **Communication skills solid** - clear explanation of trade-offs
- ⚠️ **Over-engineering tendency under pressure** - converted data unnecessarily
- ⚠️ **Time pressure impacts execution** - hasty decisions, narrow focus
- 💡 **Simplicity bias needed** - keep data structures close to problem domain
- 💡 **Post-problem reflection effective** - built clean working solution afterward
- **Gap identified:** Practice under timed conditions needed to simulate pressure better

---

## SESSION SUMMARIES

### Overview:
Each learning session builds pattern recognition across different problem categories. Early sessions focused on foundational patterns (arrays, hashing, basic trees). Later sessions introduced complex patterns (DP, advanced tree algorithms, bit manipulation).

**Key progression:** Pattern recognition emerged through repetition and applied learning from one domain to another.

### Session 5 Summary (2026-01-25 - DP Breakthrough):
- **11 problems completed** (5 trees + 6 DP)
- **Major insight:** 2D grid visualization made "think backwards" finally click
- **TreeNode refactoring:** Eliminated duplicate definitions across 13 files
- **Pattern mastery:** 2D grid DP, string DP, state tracking DP patterns
- **Confidence impact:** Shifted from DP avoidance to comfortable pattern recognition

### Session 6 Summary (2026-01-26 - Optimization & Greedy):
- **5 problems completed** (Word Break, LCS, Jump Game, Merge Intervals, Move Zeroes)
- **Major codebase optimization:** Replaced Vec<char> with string slices across 20+ files
- **String handling insight:** Rust string slices enable efficient substring operations without allocation
- **Pattern introduction:** Greedy algorithms (tracking max_reach vs all positions)
- **LCS breakthrough:** Understanding why diagonal+1 works for matching characters
- **Total progress:** 33/30 problems (110% of target)

### Session 8 - Post-Implementation Practice (2026-02-02):
- **3 problems completed** (Letter Combinations, Reverse Integer, String to Integer)
- **Pattern breadth:** Iterative backtracking, overflow handling, saturation arithmetic
- **Total progress:** 40/30 problems (133% of target)

### Session 9 - Advanced Patterns (2026-02-02 Evening):
- **3 problems completed** (Rotate Array, Single Number, Perfect Squares)
- **Rotate Array:** Three-reverse array rotation (elegant O(n) time, O(1) space solution)
- **Single Number:** XOR bit manipulation pattern (O(1) space vs HashMap O(n))
- **Perfect Squares:** Recognized unbounded knapsack DP pattern from Coin Change domain transfer
- **DP learning gap identified:** Can implement once recurrence structure is clear, but discovering recurrences independently still needs practice
- **Total progress:** 57/30 problems (190% of target)

---

## COMPLETE PROBLEM LIST (All 57 Completed)

### Easy Problems (25 total):
1. Two Sum (LC 1)
2. Best Time to Buy/Sell Stock (LC 121)
3. Contains Duplicate (LC 217)
4. Valid Anagram (LC 242)
5. Climbing Stairs (LC 70)
6. Binary Search (LC 704)
7. Validate Binary Search Tree (LC 98)
8. Invert Binary Tree (LC 226)
9. Merge Two Sorted Lists (LC 21)
10. Symmetric Tree (LC 101)
11. Maximum Depth of Binary Tree (LC 104)
12. Univalued Binary Tree (LC 965)
13. Path Sum (LC 112)
14. Move Zeroes (LC 283)
15. Min Cost Climbing Stairs (LC 746)
16. Valid Parentheses (LC 20) - Stack validation
17. Palindrome Number (LC 9) - Digit manipulation
18. Same Tree (LC 100) - Tree comparison
19. Longest Common Prefix (LC 14) - String pattern
20. Minimum Depth of Binary Tree (LC 111)
21. Remove Duplicates from Sorted Array (LC 26) - Two pointers
22. Remove Element (LC 27) - Two pointers
23. Roman to Integer (LC 13) - String parsing
24. Contains Duplicate II (LC 219) - HashMap with window
25. Single Number (LC 136) - XOR bit manipulation

### Medium Problems (32 total):
1. Longest Substring Without Repeating Characters (LC 3)
2. 3Sum (LC 15)
3. Group Anagrams (LC 49)
4. Product of Array Except Self (LC 238)
5. Container With Most Water (LC 11)
6. Maximum Subarray (LC 53)
7. Binary Tree Level Order Traversal (LC 102)
8. House Robber (LC 198)
9. Coin Change (LC 322)
10. Number of Islands (LC 200)
11. Word Break (LC 139)
12. Longest Common Subsequence (LC 1143)
13. Jump Game (LC 55)
14. Merge Intervals (LC 56)
15. Unique Paths (LC 62)
16. Unique Paths II (LC 63)
17. Minimum Path Sum (LC 64)
18. Decode Ways (LC 91)
19. Maximum Product Subarray (LC 152)
20. Diameter of Binary Tree (LC 543)
21. Path Sum II (LC 113)
22. Path Sum III (LC 437)
23. Letter Combinations of a Phone Number (LC 17) - Backtracking
24. Reverse Integer (LC 7) - Overflow handling
25. String to Integer (atoi) (LC 8) - Saturation arithmetic
26. Longest Palindromic Substring (LC 5) - Expand around center
27. Word Search (LC 79) - Backtracking DFS
28. Divide Two Integers (LC 29) - Bit manipulation
29. Add Two Numbers (LC 2) - Linked list arithmetic
30. Rotate Array (LC 189) - Three-reverse in-place rotation
31. Perfect Squares (LC 279) - Unbounded knapsack DP
32. (Next: House Robber II coming)

### Confirmed Completed but in Missing/Uncertain section:
- Largest Number (LC 179) - Custom comparator
- Longest Increasing Subsequence (LC 300) - Classic DP

---
