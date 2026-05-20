# Implementation Plan — Ada-to-Rust Migration Demo

## 1. What the Demo Proves

A defense integrator maintaining a legacy Ada 95 track-management subsystem — the kind found inside integrated air and missile defense (IAMD) command-and-control systems — can use Devin to autonomously migrate Ada packages to idiomatic Rust. Devin reads the Ada source, understands the type system and business logic, generates equivalent Rust with proper ownership semantics, writes unit tests, builds with `cargo`, iterates on compiler errors until the build is green, and opens a PR for human review. This directly addresses the pain of multiyear Ada-to-Rust modernization programs where engineering time is the bottleneck.

## 2. What Devin Does Live

Devin reads the legacy Ada track-management codebase, migrates one or more Ada packages to idiomatic Rust (preserving algorithmic correctness), writes Rust unit tests, builds and fixes compiler errors iteratively, and opens a PR — all inside a single Devin session, with a live migration dashboard showing progress.

## 3. Stack and Rationale

| Component | Choice | Source / Citation |
|---|---|---|
| Legacy language | Ada 95 (`.ads` spec + `.adb` body) | AdaCore Reference — https://learn.adacore.com/courses/intro-to-ada/ |
| Target language | Rust 2021 edition | https://doc.rust-lang.org/edition-guide/rust-2021/ |
| Ada compiler (CI) | GNAT 10 (`gnat` package on Ubuntu) | https://gcc.gnu.org/wiki/GNAT |
| Rust toolchain | `rustc` + `cargo` (stable) | Pre-installed in Devin environment |
| Domain | Track management subsystem — radar track correlation, Kalman filtering, threat classification, coordinate transforms | Public IAMD concepts; no classified material |
| Coordinate math | WGS-84 geodetic ↔ ECEF ↔ local ENU | NGA WGS-84 spec (NGA.STND.0036_1.0.0_WGS84) |
| Dashboard | FastAPI + Jinja2 HTML template | https://fastapi.tiangolo.com/ |
| Flowchart | Mermaid.js v11 via CDN | https://mermaid.js.org/ |
| CI | GitHub Actions — GNAT syntax check + Cargo build + tests | — |

## 4. Repo Layout

```
ada-rust-migration-demo/
├── README.md
├── DEMO_NOTES.md
├── docs/
│   ├── IMPLEMENTATION_PLAN.md          ← This file
│   ├── flowchart.html                  ← Standalone shareable HTML flowchart
│   └── flowchart.png                   ← Rasterized version
│
├── ada_source/                         ← Legacy Ada 95 codebase (the "before" state)
│   ├── track_manager.gpr              ← GNAT project file
│   ├── core/
│   │   ├── track_types.ads            ← Core record types and enumerations
│   │   ├── track_types.adb            ← Type utility bodies
│   │   ├── track_store.ads            ← Track database / store spec
│   │   ├── track_store.adb            ← Track store body (array-based)
│   │   ├── track_correlator.ads       ← Correlation engine spec
│   │   ├── track_correlator.adb       ← Correlation engine body
│   │   ├── kalman_filter.ads          ← Kalman filter spec
│   │   └── kalman_filter.adb          ← Kalman filter body
│   ├── comms/
│   │   ├── message_types.ads          ← Link-16 style message types
│   │   ├── message_encoder.ads        ← Message encoding spec
│   │   └── message_encoder.adb        ← Message encoding body
│   ├── navigation/
│   │   ├── coordinate_types.ads       ← Geodetic/ECEF/ENU type defs
│   │   ├── coordinate_transform.ads   ← Coordinate transform spec
│   │   └── coordinate_transform.adb   ← Coordinate transform body
│   └── utils/
│       ├── math_utils.ads             ← Fixed-point math helpers
│       ├── math_utils.adb             ← Math utility body
│       ├── logger.ads                 ← Logging abstraction spec
│       └── logger.adb                 ← Logging body
│
├── rust_target/                        ← Target Rust crate (Devin populates live)
│   ├── Cargo.toml                     ← Pre-configured crate manifest
│   └── src/
│       ├── lib.rs                     ← Module declarations (empty stubs)
│       └── (Devin writes modules here)
│
├── tests/
│   ├── test_runner.py                 ← Equivalence test harness
│   └── test_cases/
│       └── coordinate_transform.json  ← Golden test vectors
│
├── dashboard/
│   ├── app.py                         ← FastAPI migration dashboard
│   ├── state.json                     ← Migration progress state
│   └── templates/
│       └── index.html                 ← Dashboard template
│
└── .github/
    └── workflows/
        └── ci.yml                     ← GNAT check + Cargo build + tests
```

## 5. Flowchart Outline

**Nodes:**
1. REPO — Ada source repository (initial state)
2. PROMPT — Presenter prompts Devin to migrate
3. ANALYZE — Devin reads Ada packages, maps types and dependencies
4. MIGRATE — Devin generates idiomatic Rust code
5. BUILD — Devin runs `cargo build`, captures errors
6. FIX — Devin iterates on compiler errors
7. TEST — Devin writes and runs `cargo test`
8. DASHBOARD — Live migration dashboard shows progress
9. PR — Devin opens PR with migrated code
10. REVIEW — Engineer reviews side-by-side diff

**Edges:** REPO → PROMPT → ANALYZE → MIGRATE → BUILD → FIX (loop back to BUILD) → TEST → PR → REVIEW. DASHBOARD connected to ANALYZE, MIGRATE, BUILD, TEST as a side channel.

## 6. Runtime Plan

The demo is **runnable** via a Python-based equivalence test harness and the Rust build system:

- **Ada source**: compiles with `gnatmake` (CI validates syntax). Not executed at runtime — serves as the "before" for Devin to read.
- **Rust target**: `cargo build` and `cargo test` run inside Devin's environment.
- **Equivalence tests**: `python tests/test_runner.py` compares Rust output against golden vectors derived from the Ada math.
- **Dashboard**: `uvicorn dashboard.app:app --port 5000` shows live migration status, updated by writing to `dashboard/state.json`.

**Presenter actions:** Show the repo → prompt Devin → watch the dashboard → review the PR.

## 7. CI Plan

Single GitHub Actions workflow (`.github/workflows/ci.yml`):
1. Install GNAT, check Ada source syntax (`gnatmake -c -gnatc`)
2. Install Rust stable, run `cargo build` and `cargo test` in `rust_target/`
3. Run `python tests/test_runner.py` for equivalence validation
4. Lint check: `cargo clippy` (when Rust code exists)

## 8. Risks and Unknowns

- **GNAT version parity**: Ubuntu's GNAT 10 supports Ada 2012 features. The demo uses Ada 95 subset to avoid compatibility issues.
- **Ada runtime libraries**: The demo doesn't use Ada.Numerics or tasking constructs that might be hard to install in CI. Math is implemented with custom fixed-point types.
- **Equivalence testing**: Golden test vectors are pre-computed from the Ada algorithms. The Rust output must match within floating-point tolerance (1e-9 for coordinates).
- **Kalman filter complexity**: Simplified 2D constant-velocity model to keep the migration tractable in a live demo (~15 min). Full 6-DOF would be too large.
