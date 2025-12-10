# Period Manager - Simple Slide Diagram

## Option 1: Horizontal Flow (Best for Wide Slides)

```mermaid
flowchart LR
    C[/"Component<br/>requests new period"/]
    Q[("Request<br/>Queue")]
    H["Calculate<br/>Harmonic<br/>Periods"]
    S{"Schedulable?"}
    B["Broadcast<br/>to All"]
    X[/"All Components<br/>Updated"/]

    C --> Q --> H --> S
    S -->|"Yes"| B --> X
    S -->|"No"| R["Reject"]

    style C stroke:#1976d2,stroke-width:2px
    style H stroke:#388e3c,stroke-width:2px
    style S stroke:#f57c00,stroke-width:2px
    style B stroke:#7b1fa2,stroke-width:2px
    style X stroke:#388e3c,stroke-width:2px
    style R stroke:#d32f2f,stroke-width:2px
```

---

## Option 2: Vertical Flow (Best for Narrow Slides)

```mermaid
flowchart TB
    C["Component A<br/>requests 5ms period"] --> Q["Request Queue"]
    Q --> PM["Period Manager"]
    PM --> H["Harmonic Recalculation"]
    H --> S{"RMS<br/>Schedulable?"}
    S -->|"U ≤ 1.0"| B["Broadcast Changes"]
    S -->|"U > 1.0"| R["Reject Request"]
    B --> ALL["All Components Updated:<br/>A=5ms, B=10ms, C=20ms"]

    style C stroke:#1976d2,stroke-width:2px
    style PM stroke:#f57c00,stroke-width:2px
    style H stroke:#388e3c,stroke-width:2px
    style S stroke:#f57c00,stroke-width:2px
    style B stroke:#7b1fa2,stroke-width:2px
    style ALL stroke:#388e3c,stroke-width:2px
    style R stroke:#d32f2f,stroke-width:2px
```

---

## Option 3: Compact with Icons (Minimal Text)

```mermaid
flowchart LR
    REQ["Request"] --> CALC["Calculate"] --> CHECK{"Schedulable?"} --> NOTIFY["Broadcast"]
    CHECK -->|"No"| FAIL["Reject"]

    style REQ stroke:#1976d2,stroke-width:2px
    style CALC stroke:#388e3c,stroke-width:2px
    style CHECK stroke:#f57c00,stroke-width:2px
    style NOTIFY stroke:#388e3c,stroke-width:2px
    style FAIL stroke:#d32f2f,stroke-width:2px
```

---

## Option 4: Labeled Steps (Presentation Ready)

```mermaid
flowchart LR
    subgraph Step1["1. Request"]
        A["Component"]
    end
    subgraph Step2["2. Recalculate"]
        B["Harmonic<br/>Periods"]
    end
    subgraph Step3["3. Verify"]
        C["Schedulability<br/>Analysis"]
    end
    subgraph Step4["4. Update"]
        D["All Components"]
    end

    A --> B --> C --> D

    style Step1 stroke:#1976d2,stroke-width:2px
    style Step2 stroke:#388e3c,stroke-width:2px
    style Step3 stroke:#f57c00,stroke-width:2px
    style Step4 stroke:#7b1fa2,stroke-width:2px
```

---

## Option 5: Before/After with Manager (Most Visual)

```mermaid
flowchart TB
    subgraph Before["Before Request"]
        direction LR
        B1["A: 10ms"]
        B2["B: 20ms"]
        B3["C: 40ms"]
    end

    Before -->|"A requests 5ms"| PM["Period Manager<br/>━━━━━━━━━━━━━<br/>1. Harmonic Calc<br/>2. Schedulability<br/>3. Broadcast"]

    PM --> After

    subgraph After["After Update"]
        direction LR
        A1["A: 5ms"]
        A2["B: 10ms"]
        A3["C: 20ms"]
    end

    style PM stroke:#f57c00,stroke-width:2px
    style Before stroke:#f57c00,stroke-width:2px
    style After stroke:#388e3c,stroke-width:2px
```

---

## Option 6: Sequence-Style (Shows Timing)

```mermaid
sequenceDiagram
    participant C as Component
    participant PM as Period Manager
    participant All as All Components

    C->>PM: Request new period
    PM->>PM: Calculate harmonic periods
    PM->>PM: Check schedulability
    PM->>All: Broadcast new periods
    All->>All: Update & continue
```
