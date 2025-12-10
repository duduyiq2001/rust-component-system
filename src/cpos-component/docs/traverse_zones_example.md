# Traverse Zones Algorithm - Worked Example

This document illustrates how the `traverse_zones` function works to find valid harmonic period configurations by traversing backward through the zone graph.

---

## Problem Setup

Consider 3 components with the following discrete period options (in ms):

| Component | Period Options |
|-----------|----------------|
| C0 (fastest) | [5, 10, 20] |
| C1 (middle) | [10, 20, 40] |
| C2 (slowest) | [20, 40, 80] |

**Goal**: Find all valid harmonic period assignments where each slower component's period is an integer multiple of the faster component's period.

---

## Phase 1: Build Harmonic Zones (Forward Pass)

### Step 1.1: C0 → C1 Zones

Calculate multiplier range:
- `m_min = max(1, C1_min / C0_max) = max(1, 10/20) = 1`
- `m_max = max(1, C1_max / C0_min) = max(1, 40/5) = 8`

For each multiplier m, compute `(C0 × m) ∩ C1`:

```
m=1: [5,10,20] × 1 = [5,10,20]  ∩ [10,20,40] = [10,20]     ✓
m=2: [5,10,20] × 2 = [10,20,40] ∩ [10,20,40] = [10,20,40]  ✓
m=4: [5,10,20] × 4 = [20,40,80] ∩ [10,20,40] = [20,40]     ✓
m=8: [5,10,20] × 8 = [40,80,160] ∩ [10,20,40] = [40]       ✓
```

**source_map[0]** = [(1, [10,20]), (2, [10,20,40]), (4, [20,40]), (8, [40])]

### Step 1.2: C1 → C2 Zones

Calculate multiplier range:
- `m_min = max(1, C2_min / C1_max) = max(1, 20/40) = 1`
- `m_max = max(1, C2_max / C1_min) = max(1, 80/10) = 8`

For each multiplier m, compute `(C1 × m) ∩ C2`:

```
m=1: [10,20,40] × 1 = [10,20,40]  ∩ [20,40,80] = [20,40]    ✓
m=2: [10,20,40] × 2 = [20,40,80]  ∩ [20,40,80] = [20,40,80] ✓
m=4: [10,20,40] × 4 = [40,80,160] ∩ [20,40,80] = [40,80]    ✓
m=8: [10,20,40] × 8 = [80,160,320] ∩ [20,40,80] = [80]      ✓
```

**source_map[1]** = [(1, [20,40]), (2, [20,40,80]), (4, [40,80]), (8, [80])]

---

## Phase 2: Traverse Zones (Backward Pass)

The algorithm starts from the **last zone** (C1→C2) and works backward to find all valid paths.

### Visual Representation of Zone Graph

```mermaid
flowchart TB
    subgraph Level0["Level 0: C0 options"]
        C0_5["5"]
        C0_10["10"]
        C0_20["20"]
    end

    subgraph Level1["Level 1: C0→C1 Zones"]
        Z0_1["Zone(m=1)<br/>[10,20]"]
        Z0_2["Zone(m=2)<br/>[10,20,40]"]
        Z0_4["Zone(m=4)<br/>[20,40]"]
        Z0_8["Zone(m=8)<br/>[40]"]
    end

    subgraph Level2["Level 2: C1→C2 Zones"]
        Z1_1["Zone(m=1)<br/>[20,40]"]
        Z1_2["Zone(m=2)<br/>[20,40,80]"]
        Z1_4["Zone(m=4)<br/>[40,80]"]
        Z1_8["Zone(m=8)<br/>[80]"]
    end

    C0_10 --> Z0_1
    C0_20 --> Z0_1
    C0_5 --> Z0_2
    C0_10 --> Z0_2
    C0_20 --> Z0_2
    C0_5 --> Z0_4
    C0_10 --> Z0_4
    C0_5 --> Z0_8

    Z0_1 -.->|"÷1→[10,20]"| Z1_1
    Z0_1 -.->|"÷1→[10,20]"| Z1_2
    Z0_2 -.->|"÷2→[5,10,20]"| Z1_1
    Z0_2 -.->|"÷2→[5,10,20]"| Z1_2
    Z0_4 -.->|"÷4→[5,10]"| Z1_1
    Z0_4 -.->|"÷4→[5,10]"| Z1_2

    style Z1_2 stroke:#388e3c,stroke-width:3px
    style Z0_2 stroke:#1976d2,stroke-width:2px
```

---

## Detailed Traversal Steps

### Starting Point: source_map[1] (C1→C2 zones)

We iterate through each zone in source_map[1]:

---

### Traversal 1: Zone (m=2, [20,40,80]) at Level 1

**Call**: `traverse_zones(level=1, mul=2, zone=[20,40,80], source_map)`

**Step 1**: Reduce zone by multiplier
```
reduced = [20,40,80] / 2 = [10,20,40]
```
This gives us C1 period options that lead to C2 periods [20,40,80].

**Step 2**: Look for matching zones in source_map[0] (C0→C1)

For each zone in source_map[0], compute intersection with reduced:

```
Zone(m=1, [10,20]):   [10,20] ∩ [10,20,40] = [10,20]     ✓ match!
Zone(m=2, [10,20,40]): [10,20,40] ∩ [10,20,40] = [10,20,40] ✓ match!
Zone(m=4, [20,40]):   [20,40] ∩ [10,20,40] = [20,40]     ✓ match!
Zone(m=8, [40]):      [40] ∩ [10,20,40] = [40]           ✓ match!
```

**Step 3**: Recursive calls for each matching zone

---

#### Sub-traversal 1.1: Zone(m=2, [10,20,40]) → joined=[10,20,40]

**Call**: `traverse_zones(level=0, mul=2, zone=[10,20,40], source_map)`

**Step**: Reduce by multiplier
```
reduced = [10,20,40] / 2 = [5,10,20]
```

**Base case**: level < 0 after next recursion, so we return each period in the zone as single-element paths:

**Return**: [[5], [10], [20]]

---

#### Back to Level 1: Build paths using `prev_period * mul`

For each sub_path returned, we compute the next period by multiplying the last element by the multiplier:

```
sub_path = [5]  → prev_period = 5  → current_period = 5 × 2 = 10  → path = [5, 10]
sub_path = [10] → prev_period = 10 → current_period = 10 × 2 = 20 → path = [10, 20]
sub_path = [20] → prev_period = 20 → current_period = 20 × 2 = 40 → path = [20, 40]
```

**Return to caller**: [[5, 10], [10, 20], [20, 40]]

---

#### Back to Top Level: Add C2 periods

Now at the top level (processing zone=[20,40,80] with mul=2), we again apply `prev_period * mul`:

```
path = [5, 10]  → prev_period = 10 → current_period = 10 × 2 = 20 → final = [5, 10, 20]
path = [10, 20] → prev_period = 20 → current_period = 20 × 2 = 40 → final = [10, 20, 40]
path = [20, 40] → prev_period = 40 → current_period = 40 × 2 = 80 → final = [20, 40, 80]
```

---

## The Key Fix: Using `prev_period * mul`

The critical insight is that **each path determines its own next period**:

```rust
// WRONG (old buggy code):
path.push(zone[0]);  // Always picks first element!

// CORRECT (fixed code):
let prev_period = *path.last().unwrap();
let current_period = prev_period * mul;
path.push(current_period);
```

This ensures that:
- Path `[5]` leads to `[5, 10]` (5 × 2 = 10), not `[5, 10]` always
- Path `[20]` leads to `[20, 40]` (20 × 2 = 40), not `[20, 10]` incorrectly

---

## Complete Path Construction

Here's how full paths are built with the correct algorithm:

```mermaid
flowchart LR
    subgraph Path1["Path 1: [5, 10, 20]"]
        P1_C0["C0: 5ms"]
        P1_C1["C1: 10ms"]
        P1_C2["C2: 20ms"]
        P1_C0 -->|"×2"| P1_C1 -->|"×2"| P1_C2
    end

    subgraph Path2["Path 2: [10, 20, 40]"]
        P2_C0["C0: 10ms"]
        P2_C1["C1: 20ms"]
        P2_C2["C2: 40ms"]
        P2_C0 -->|"×2"| P2_C1 -->|"×2"| P2_C2
    end

    subgraph Path3["Path 3: [20, 40, 80]"]
        P3_C0["C0: 20ms"]
        P3_C1["C1: 40ms"]
        P3_C2["C2: 80ms"]
        P3_C0 -->|"×2"| P3_C1 -->|"×2"| P3_C2
    end

    style Path1 stroke:#388e3c,stroke-width:2px
    style Path2 stroke:#1976d2,stroke-width:2px
    style Path3 stroke:#7b1fa2,stroke-width:2px
```

---

## Algorithm Pseudocode (Corrected)

```
traverse_zones(level, mul, zone, source_map):
    results = []

    # Base case: level < 0, return each period in zone as single-element path
    if level < 0:
        return [[p] for p in zone]

    # Step 1: Reduce current zone by multiplier to get previous level's periods
    reduced = zone / mul   # e.g., [20,40,80] / 2 = [10,20,40]

    # Recursive case: find matching zones at previous level
    for (prev_mul, prev_zone) in source_map[level]:
        # Find intersection: which periods work for both?
        joined = merge_join(reduced, prev_zone)

        if joined is not empty:
            # Recurse to find paths from start to here
            sub_paths = traverse_zones(level - 1, prev_mul, joined, source_map)

            # Extend each sub-path with the CORRECT current period
            for path in sub_paths:
                prev_period = path[-1]           # Last element of path
                current_period = prev_period * mul  # Multiply to get next level
                path.append(current_period)
                results.append(path)

    return results
```

---

## Execution Trace for 3 Components

This trace shows processing ONE of the C1→C2 zones (m=2, [20,40,80]). The full algorithm processes ALL zones.

```
┌──────────────────────────────────────────────────────────────────────────┐
│ INITIAL CALL                                                              │
│ traverse_zones(level=1, mul=2, zone=[20,40,80])                          │
├──────────────────────────────────────────────────────────────────────────┤
│ Step 1: Reduce zone by multiplier                                         │
│   reduced = [20,40,80] / 2 = [10,20,40]                                  │
│                                                                           │
│ Step 2: For each zone in source_map[0], compute merge_join with reduced  │
│                                                                           │
│   source_map[0] = [(m=1, [10,20]), (m=2, [10,20,40]),                    │
│                    (m=4, [20,40]), (m=8, [40])]                          │
│                                                                           │
│   Zone(m=1, [10,20])    ∩ [10,20,40] = [10,20]    ✓ non-empty, recurse! │
│   Zone(m=2, [10,20,40]) ∩ [10,20,40] = [10,20,40] ✓ non-empty, recurse! │
│   Zone(m=4, [20,40])    ∩ [10,20,40] = [20,40]    ✓ non-empty, recurse! │
│   Zone(m=8, [40])       ∩ [10,20,40] = [40]       ✓ non-empty, recurse! │
│                                                                           │
└──────────────────────────────────────────────────────────────────────────┘

┌──────────────────────────────────────────────────────────────────────────┐
│ RECURSIVE CALL #1: Zone(m=1, [10,20]) with joined=[10,20]                │
│ traverse_zones(level=0, mul=1, zone=[10,20])                             │
├──────────────────────────────────────────────────────────────────────────┤
│ reduced = [10,20] / 1 = [10,20]                                          │
│                                                                           │
│ level=0, check source_map[-1]: doesn't exist                             │
│ BASE CASE: return [[10], [20]]                                           │
├──────────────────────────────────────────────────────────────────────────┤
│ Back at level=1, process sub_paths with mul=1:                           │
│                                                                           │
│   path=[10] → prev=10 → current=10×1=10 → [10, 10]                       │
│   path=[20] → prev=20 → current=20×1=20 → [20, 20]                       │
│                                                                           │
│ Collected from this zone: [[10,10], [20,20]]                             │
└──────────────────────────────────────────────────────────────────────────┘

┌──────────────────────────────────────────────────────────────────────────┐
│ RECURSIVE CALL #2: Zone(m=2, [10,20,40]) with joined=[10,20,40]          │
│ traverse_zones(level=0, mul=2, zone=[10,20,40])                          │
├──────────────────────────────────────────────────────────────────────────┤
│ reduced = [10,20,40] / 2 = [5,10,20]                                     │
│                                                                           │
│ level=0, check source_map[-1]: doesn't exist                             │
│ BASE CASE: return [[5], [10], [20]]                                      │
├──────────────────────────────────────────────────────────────────────────┤
│ Back at level=1, process sub_paths with mul=2:                           │
│                                                                           │
│   path=[5]  → prev=5  → current=5×2=10  → [5, 10]                        │
│   path=[10] → prev=10 → current=10×2=20 → [10, 20]                       │
│   path=[20] → prev=20 → current=20×2=40 → [20, 40]                       │
│                                                                           │
│ Collected from this zone: [[5,10], [10,20], [20,40]]                     │
└──────────────────────────────────────────────────────────────────────────┘

┌──────────────────────────────────────────────────────────────────────────┐
│ RECURSIVE CALL #3: Zone(m=4, [20,40]) with joined=[20,40]                │
│ traverse_zones(level=0, mul=4, zone=[20,40])                             │
├──────────────────────────────────────────────────────────────────────────┤
│ reduced = [20,40] / 4 = [5,10]                                           │
│                                                                           │
│ level=0, check source_map[-1]: doesn't exist                             │
│ BASE CASE: return [[5], [10]]                                            │
├──────────────────────────────────────────────────────────────────────────┤
│ Back at level=1, process sub_paths with mul=4:                           │
│                                                                           │
│   path=[5]  → prev=5  → current=5×4=20  → [5, 20]                        │
│   path=[10] → prev=10 → current=10×4=40 → [10, 40]                       │
│                                                                           │
│ Collected from this zone: [[5,20], [10,40]]                              │
└──────────────────────────────────────────────────────────────────────────┘

┌──────────────────────────────────────────────────────────────────────────┐
│ RECURSIVE CALL #4: Zone(m=8, [40]) with joined=[40]                      │
│ traverse_zones(level=0, mul=8, zone=[40])                                │
├──────────────────────────────────────────────────────────────────────────┤
│ reduced = [40] / 8 = [5]                                                 │
│                                                                           │
│ level=0, check source_map[-1]: doesn't exist                             │
│ BASE CASE: return [[5]]                                                  │
├──────────────────────────────────────────────────────────────────────────┤
│ Back at level=1, process sub_paths with mul=8:                           │
│                                                                           │
│   path=[5] → prev=5 → current=5×8=40 → [5, 40]                           │
│                                                                           │
│ Collected from this zone: [[5,40]]                                       │
└──────────────────────────────────────────────────────────────────────────┘

┌──────────────────────────────────────────────────────────────────────────┐
│ BACK AT TOP LEVEL: Combine all paths from level=1                        │
│ (processing C1→C2 zone=[20,40,80] with mul=2)                            │
├──────────────────────────────────────────────────────────────────────────┤
│ All paths collected from recursive calls:                                │
│   From Zone(m=1): [[10,10], [20,20]]                                     │
│   From Zone(m=2): [[5,10], [10,20], [20,40]]                             │
│   From Zone(m=4): [[5,20], [10,40]]                                      │
│   From Zone(m=8): [[5,40]]                                               │
│                                                                           │
│ Now extend each path with mul=2 (the C1→C2 multiplier):                  │
│                                                                           │
│   [10,10] → prev=10 → current=10×2=20 → [10, 10, 20]  ✓                  │
│   [20,20] → prev=20 → current=20×2=40 → [20, 20, 40]  ✓                  │
│   [5,10]  → prev=10 → current=10×2=20 → [5, 10, 20]   ✓                  │
│   [10,20] → prev=20 → current=20×2=40 → [10, 20, 40]  ✓                  │
│   [20,40] → prev=40 → current=40×2=80 → [20, 40, 80]  ✓                  │
│   [5,20]  → prev=20 → current=20×2=40 → [5, 20, 40]   ✓                  │
│   [10,40] → prev=40 → current=40×2=80 → [10, 40, 80]  ✓                  │
│   [5,40]  → prev=40 → current=40×2=80 → [5, 40, 80]   ✓                  │
│                                                                           │
│ RETURN: 8 configurations from just this one C1→C2 zone (m=2)             │
└──────────────────────────────────────────────────────────────────────────┘

Note: The full algorithm also processes the other C1→C2 zones:
  - Zone(m=1, [20,40])  → generates more configurations
  - Zone(m=4, [40,80])  → generates more configurations
  - Zone(m=8, [80])     → generates more configurations

Total: 12 valid configurations from all zones combined.
```

---

## Final Result: All Valid Harmonic Configurations

With the corrected algorithm, we find **12 valid configurations** (from all zones, not just m=2):

| Config | C0 | C1 | C2 | Multipliers | Notes |
|--------|----|----|----|--------------| ------|
| 1 | 5ms | 10ms | 20ms | ×2, ×2 | Fastest, highest utilization |
| 2 | 5ms | 10ms | 40ms | ×2, ×4 | |
| 3 | 5ms | 10ms | 80ms | ×2, ×8 | |
| 4 | 5ms | 20ms | 40ms | ×4, ×2 | |
| 5 | 5ms | 20ms | 80ms | ×4, ×4 | |
| 6 | 5ms | 40ms | 80ms | ×8, ×2 | |
| 7 | 10ms | 20ms | 40ms | ×2, ×2 | |
| 8 | 10ms | 20ms | 80ms | ×2, ×4 | |
| 9 | 10ms | 40ms | 80ms | ×4, ×2 | |
| 10 | 20ms | 20ms | 40ms | ×1, ×2 | C0 = C1 |
| 11 | 20ms | 40ms | 80ms | ×2, ×2 | |
| 12 | 20ms | 40ms | 40ms | ×2, ×1 | C1 = C2 |

*The algorithm selects the configuration with **highest utilization ≤ 1.0** (shortest periods that maximize CPU usage while remaining schedulable).

---

## Simple Slide Diagram

```mermaid
flowchart TB
    subgraph Input["Component Period Options"]
        I0["C0: [5,10,20]"]
        I1["C1: [10,20,40]"]
        I2["C2: [20,40,80]"]
    end

    subgraph Forward["Forward: Build Zones"]
        F1["C0×m ∩ C1 = zones"]
        F2["C1×m ∩ C2 = zones"]
    end

    subgraph Backward["Backward: Traverse"]
        B1["Start at C2 zones"]
        B2["Recurse to previous level"]
        B3["Base case: return periods"]
        B4["Unwind: current = prev × mul"]
    end

    subgraph Output["Valid Configurations"]
        O1["[5,10,20]"]
        O2["[10,20,40]"]
        O3["[20,40,80]"]
        O4["... (12 total)"]
    end

    Input --> Forward --> Backward --> Output

    style Forward stroke:#1976d2,stroke-width:2px
    style Backward stroke:#388e3c,stroke-width:2px
    style Output stroke:#7b1fa2,stroke-width:2px
```

---

## Key Insights

1. **Forward Pass**: Builds a graph of "harmonic zones" - sets of periods that satisfy the harmonic constraint between adjacent components.

2. **Backward Pass**: Traverses this graph from the slowest component to the fastest, finding all valid paths.

3. **Path-Dependent Period Selection**: Each path determines its own next period via `prev_period * mul`. This is the critical fix - we don't just pick `zone[0]`!

4. **Merge Join**: Efficiently finds intersection of sorted arrays in O(n) time.

5. **Optimal Selection**: After finding all valid configurations, pick the one with **highest CPU utilization ≤ 1.0** (U = Σ exec_time/period). This maximizes resource usage while ensuring schedulability.

---

## Bug Fix Summary

**Before (buggy)**:
```rust
path.push(zone[0]);  // Always picks first element of zone
```
This would incorrectly produce paths like `[5, 10, 20]`, `[10, 10, 20]`, `[20, 10, 20]` - all using 20 (zone[0] of final zone).

**After (correct)**:
```rust
let prev_period = *path.last().unwrap();
let current_period = prev_period * mul;
path.push(current_period);
```
This correctly produces `[5, 10, 20]`, `[10, 20, 40]`, `[20, 40, 80]` - each path with its own consistent harmonic chain.
