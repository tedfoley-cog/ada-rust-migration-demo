# Ada-to-Rust Migration Demo — Track Management Subsystem

> **Devin AI** autonomously migrating a legacy Ada 95 defense track-management codebase to idiomatic Rust — reading source, generating code, building, iterating on compiler errors, writing tests, and opening a PR for human review.

---

## Demo Flow

> For the full interactive version, see [`docs/flowchart.html`](docs/flowchart.html).

```mermaid
flowchart TD
  REPO[Ada Source Repository]
  PROMPT[Prompt Devin to Migrate]
  ANALYZE[Read Ada Packages]
  MAP[Map Types and Dependencies]
  MIGRATE[Generate Idiomatic Rust]
  BUILD[Run cargo build]
  DECIDE{Build Passes?}
  FIX[Fix Compiler Errors]
  TEST[Write and Run cargo test]
  TRESULT{Tests Pass?}
  DASHBOARD[Live Migration Dashboard]
  PR[Open Pull Request]
  REVIEW[Engineer Reviews PR]

  REPO --> PROMPT
  PROMPT --> ANALYZE
  ANALYZE --> MAP
  MAP --> MIGRATE
  MIGRATE --> BUILD
  BUILD --> DECIDE
  DECIDE -- Yes --> TEST
  DECIDE -- No --> FIX
  FIX --> BUILD
  TEST --> TRESULT
  TRESULT -- Yes --> PR
  TRESULT -- No --> FIX
  PR --> REVIEW

  ANALYZE -.-> DASHBOARD
  MIGRATE -.-> DASHBOARD
  BUILD -.-> DASHBOARD
  TEST -.-> DASHBOARD
```

<details>
<summary>Flowchart PNG (fallback)</summary>

![Demo Flow](docs/flowchart.png)

</details>

---

## What This Demo Shows

A defense integrator maintaining a legacy Ada 95 track-management subsystem — representative of the kind found inside integrated air and missile defense command-and-control systems — needs to migrate to Rust for memory safety, modern tooling, and long-term maintainability. The codebase contains 10 Ada packages (~900 lines) implementing radar track correlation, Kalman filtering, WGS-84 coordinate transforms, and Link-16 style message encoding.

Devin performs the migration **live** — reading the Ada source, generating idiomatic Rust with proper ownership and type semantics, building with `cargo`, iterating on compiler errors, writing unit tests, and opening a PR. A real-time migration dashboard shows progress as each module is converted.

---

## What Devin Does Live

In a single Devin session against this repo, the presenter prompts Devin to migrate the Ada track-management packages to Rust. Devin:

1. **Reads and understands** the Ada source — maps type hierarchies, package dependencies, and mathematical algorithms.
2. **Generates idiomatic Rust** — translates Ada records to Rust structs with `#[derive]`, Ada enumerations to Rust enums, Ada subprograms to Rust impl blocks. Converts Ada's in/out parameter passing to Rust's ownership model.
3. **Builds iteratively** — runs `cargo build`, reads compiler errors, fixes type mismatches, lifetime issues, and missing trait implementations. The audience watches Devin's fix-build loop in real time.
4. **Writes and runs tests** — generates `#[test]` functions validating equivalence against golden test vectors from the Ada math.
5. **Opens a PR** with the complete migration, showing Ada-to-Rust diffs side by side.

The **migration dashboard** (FastAPI, auto-refreshing) shows module-by-module progress: pending → active → building → testing → done.

---

## How the Demo Runs

**Trigger:** In a fresh Devin session against this repo, prompt:

> *Migrate the Ada track management packages in `ada_source/` to idiomatic Rust in `rust_target/src/`. Start with `coordinate_types` and `coordinate_transform`, then work through the remaining packages. For each module: read the Ada spec and body, write the Rust equivalent, add unit tests, and run `cargo build` and `cargo test` until everything passes. Update `dashboard/state.json` as you complete each module.*

**What happens next:**
- Devin reads the Ada `.ads` (spec) and `.adb` (body) files, understands the type system and algorithms.
- Devin writes Rust modules in `rust_target/src/`, updates `lib.rs` to declare them.
- Devin runs `cargo build`, hits compiler errors (type mismatches, ownership issues), fixes them iteratively.
- Devin writes `#[test]` functions and runs `cargo test`.
- Devin updates `dashboard/state.json` — the dashboard auto-refreshes to show progress.
- Devin opens a PR with all migrated modules.

**Visual outputs the audience sees:**
- The migration dashboard at `http://localhost:5000/` showing modules turning green.
- Devin's session showing the fix-build loop in real time.
- The final PR with side-by-side Ada/Rust diffs.

### Local Development

```bash
# Start the migration dashboard
uvicorn dashboard.app:app --host 0.0.0.0 --port 5000 --reload

# Validate Ada source compiles
cd ada_source && mkdir -p obj && gprbuild -c -gnatc -P track_manager.gpr

# Build & test Rust target (after migration)
cd rust_target && cargo build && cargo test

# Run equivalence tests
python tests/test_runner.py
```

---

## Repo Layout

```
ada-rust-migration-demo/
├── README.md                              ← You are here
├── DEMO_NOTES.md                          ← Presenter cheat sheet
├── docs/
│   ├── IMPLEMENTATION_PLAN.md             ← Design rationale and research citations
│   ├── flowchart.html                     ← Interactive flowchart (open in browser)
│   └── flowchart.png                      ← Rasterized fallback
│
├── ada_source/                            ← Legacy Ada 95 codebase (15 files)
│   ├── track_manager.gpr                  ← GNAT project file
│   ├── core/                              ← Track management engine
│   │   ├── track_types.ads                ← Core types: Track_Record, IFF_Code, etc.
│   │   ├── track_store.ads + .adb         ← Fixed-size track database
│   │   ├── track_correlator.ads + .adb    ← Nearest-neighbour correlation
│   │   ├── kalman_filter.ads + .adb       ← 2-D constant-velocity Kalman filter
│   ├── comms/                             ← Data-link messaging
│   │   ├── message_types.ads              ← Link-16 J-series message defs
│   │   ├── message_encoder.ads + .adb     ← Track-to-message encoding
│   ├── navigation/                        ← Coordinate transforms
│   │   ├── coordinate_types.ads           ← WGS-84 geodetic/ECEF/ENU types
│   │   ├── coordinate_transform.ads + .adb← Geodetic <-> ECEF <-> ENU
│   └── utils/                             ← Shared utilities
│       ├── math_utils.ads + .adb          ← Angular math, clamping
│       ├── logger.ads + .adb              ← Severity-based logging
│
├── rust_target/                           ← Target Rust crate (Devin populates live)
│   ├── Cargo.toml
│   └── src/lib.rs                         ← Module stubs
│
├── tests/                                 ← Equivalence test harness
│   ├── test_runner.py
│   └── test_cases/coordinate_transform.json
│
├── dashboard/                             ← Real-time migration dashboard
│   ├── app.py                             ← FastAPI server
│   ├── state.json                         ← Migration progress state
│   └── templates/index.html               ← Dashboard UI
│
└── .github/workflows/ci.yml              ← Ada check + Rust build + tests
```

---

## Key Concepts

| Term | Description |
|---|---|
| **Track** | A fused representation of a detected object (aircraft, missile, ship) with kinematic state and identity |
| **Correlation** | Associating a new sensor report with an existing track using distance and velocity gates |
| **Kalman Filter** | Recursive estimator that smooths noisy measurements into a best-estimate track state |
| **WGS-84** | World Geodetic System 1984 — the standard reference ellipsoid for GPS and defense systems |
| **ECEF** | Earth-Centered Earth-Fixed coordinate frame |
| **ENU** | East-North-Up local coordinate frame relative to a reference point |
| **IFF** | Identification Friend or Foe — classification of detected objects |
| **Link-16** | NATO standard tactical data link for real-time information exchange |
| **J-series** | Message format family within Link-16 (J3.2 = air track, J3.3 = surface track, etc.) |
| **GNAT** | GNU Ada Compiler, part of GCC — used to validate Ada source in CI |
