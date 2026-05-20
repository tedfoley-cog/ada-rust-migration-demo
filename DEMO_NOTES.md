# Demo Cheat Sheet — Ada-to-Rust Migration

## Setup (do this before joining the call)
- [ ] Open the repo tab in a browser; have `ada_source/core/track_types.ads` visible as the "before" view
- [ ] In a fresh Devin session against this repo, open a second browser tab on `http://localhost:5000/` (the migration dashboard — start it with `uvicorn dashboard.app:app --port 5000`)

## Demo Flow
1. Walk the audience through `ada_source/` — 15 Ada files, ~900 lines of real Ada 95 code with Kalman filters, coordinate transforms, and Link-16 message encoding. *This is what a defense contractor's legacy codebase actually looks like.*
2. Prompt Devin in the session: *"Migrate the Ada track management packages in `ada_source/` to idiomatic Rust in `rust_target/src/`. Start with `coordinate_types` and `coordinate_transform`, then work through the remaining packages. For each module: read the Ada spec and body, write the Rust equivalent, add unit tests, and run `cargo build` and `cargo test` until everything passes. Update `dashboard/state.json` as you complete each module."*
3. Switch to the dashboard tab — narrate modules turning from "pending" to "active" to "done". Talking point: Devin understands Ada's type system (derived numeric types, records, enumerations, in/out parameters) and maps them to Rust's ownership model — this is not line-by-line translation, it is semantic migration.
4. When `cargo build` fails (it will — Ada's numeric type conversions don't map 1:1 to Rust), let the audience watch Devin read the compiler error, fix the type, and rebuild. *This is the iteration loop that proves Devin can handle real migration, not just toy examples.*
5. When Devin opens the PR, show the side-by-side diff — Ada spec on the left, Rust struct on the right. Point out that Devin added `#[derive(Debug, Clone, PartialEq)]`, wrote doc comments, and used Rust idioms like `Option` instead of sentinel values.
