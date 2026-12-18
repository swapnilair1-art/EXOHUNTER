EXOHUNTER/
├── Cargo.toml
└── src/
    ├── main.rs          // entry point: orchestrate simulation flow
    ├── data/
    │   ├── mod.rs       // data module entry
    │   ├── fetch.rs     // HTTP requests to NASA TAP
    │   └── model.rs     // Exoplanet struct definition
    └── sim/
        ├── mod.rs       // simulation module entry
        └── detect.rs    // detection logic (e.g., transit method)
        i think this tructure is good i will just keep this.
        