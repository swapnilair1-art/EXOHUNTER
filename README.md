<h1 style="font-size: 48px; font-family: 'Courier New''monospace; border-bottom: none; margin-bottom: -12px" align="center">EXOHUNTER</h1> 
 
<div align="center">
    <i style="color: #000000aa; margin-bottom: 24px">A bevy based Rust simulatioin</i>
    <p>
        <a href="https://github.com/swapnilair1-art/EXOHUNTER/releases/tag/v0.1.0"><img src="https://img.shields.io/badge/version-0.0.1-blue?style=flat-square" alt="Version"></a>
        <a href="https://github.com/swapnilair1-art/EXOHUNTER/blob/main/license/LICENSE"><img src="https://img.shields.io/badge/license-LICENSE-green?style=flat-square" alt="License"></a>
    </p>
    <p style="margin-top: -12px">
        <a href="https://github.com/swapnilair1-art/EXOHUNTER/tree/main/docs">Documentation</a> · <a href="https://google.com">Live Demo</a> · <a "https://github.com/swapnilair1-art/EXOHUNTER/issues">Report Bug</a>    </p>
</div>

## About 
> EXOHUNTER is a `Rust-based` exoplanet simulation and visualization project built using the `Bevy` game engine.
It fetches astronomical data from a nasa api by `reqwest::blocking` with physics-based simulation to model and visualize celestial bodies and their orbital dynamics. The simulation uses an N-body approach to explore gravitational interactions and celestial motion, with Bevy's ECS (entity-compomemt-system)  that does the simulation and the rendering with hot reload.

## Game Info 


- **Astronomical Data fetching:** Fetches exoplanet data via nasa api.
- **Data Processing:** Parses JSON responses into structured Rust data models using Serde.
- **Celestial Body Representation:** Represents celestial bodies using physical properties such as mass, position and velocity(under developememt).
- **N-body Simulation:** Models gravitational interactions between multiple celestial bodies.
- **Orbital Dynamics:** Simulates changes in celestial body positions and velocities over time.
- **2D Visualization:** Uses the Bevy game engine to render and visualize the simulation via hot reload.
- **ECS Architecture:** Uses Bevy's Entity Component System to manage simulation entities and their t

 
## Installation

### Prerequisites

- 64-bit Linux (x86_64)
- Rust toolchain and Cargo
- Required system libraries for Bevy and its rendering/audio backends

### 1. Clone the repository

```bash
git clone https://github.com/swapnilair1-art/EXOHUNTER.git
cd EXOHUNTER
```

### 2. Build the project

Build the optimized release version using Cargo:

```bash
cargo build --release
```

### 3. Run EXOHUNTER

Launch the compiled executable:

```bash
./target/release/EXOHUNTER
```

### Alternative: Download a precompiled release

You can download the precompiled Linux x86_64 package from the [GitHub Releases](https://github.com/swapnilair1-art/EXOHUNTER/releases/latest) page.

Extract the archive and run:

```bash
tar -xzf EXOHUNTER-v0.1.0-linux-x86_64.tar.gz
cd EXOHUNTER-v0.1.0
./EXOHUNTER
```

## License

EXOHUNTER is licensed under the Apache License 2.0.

You are free to use, modify and redistribute the software under the terms and conditions of this license.

A copy of the license is available in the `license/LICENSE` file.

For more information, see the [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0).
AI was not used in any of the processes.

