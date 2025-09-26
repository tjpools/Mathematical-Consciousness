# Development Guide

## Project Structure

```
space-travel-tribute/
├── src/
│   ├── main.rs          # Main game loop and entry point
│   ├── lib.rs           # Library interface for benchmarking
│   ├── game.rs          # Game state and rendering logic
│   └── physics.rs       # Physics simulation engine
├── benches/
│   └── physics_benchmark.rs  # Performance benchmarks
├── docs/
│   └── DEVELOPMENT.md   # Development guide and project structure
├── historical/
│   ├── UNIX_GENESIS.md           # How Space Travel created Unix
│   ├── HARDWARE_EVOLUTION.md    # PDP-7 to 2025 Desktop comparison
│   └── OPERATING_SYSTEMS_EVOLUTION.md  # GECOS/Multics to Unix story
├── Cargo.toml           # Project configuration
└── README.md            # Main documentation and tribute
```

## Building and Running

### Basic Usage
```bash
# Run the game with default settings
cargo run

# Run with debug output and custom fuel
cargo run -- --debug --fuel 2000 --timestep 0.005

# Run with different difficulty
cargo run -- --difficulty hard
```

### Development Commands
```bash
# Run tests
cargo test

# Run benchmarks
cargo bench

# Generate documentation
cargo doc --open

# Check code formatting
cargo fmt

# Run clippy for linting
cargo clippy

# Build optimized release
cargo build --release
```

## Performance Profiling

The benchmarks compare modern Rust performance with estimated PDP-7 constraints:

```bash
# Run physics benchmarks
cargo bench

# Profile with flamegraph (requires cargo-flamegraph)
cargo install flamegraph
cargo flamegraph --bin space-travel
```

## Historical Accuracy Notes

Our implementation balances historical authenticity with modern capabilities:

### Authentic Elements
- Terminal-only interface (no graphics)
- Real-time physics simulation
- Resource management (fuel)
- Command-line interaction
- Text-based output

### Modern Enhancements
- Memory safety (Rust ownership)
- Concurrent rendering (async/await)
- Arbitrary precision (f64 vs 18-bit)
- Dynamic memory allocation
- Advanced terminal control

## Contributing

When making changes, consider:

1. **Historical Context**: How does this change relate to the 1969 original?
2. **Educational Value**: Does this help teach computing history or physics?
3. **Performance**: How would this perform on constrained hardware?
4. **Accessibility**: Can newcomers understand the code and concepts?

## Code Style

Follow Rust conventions:
- `cargo fmt` for formatting
- `cargo clippy` for linting
- Document public APIs
- Include examples in doc comments
- Benchmark performance-critical code

## Testing Strategy

- Unit tests for physics calculations
- Integration tests for game state
- Benchmarks for performance regression
- Historical accuracy validation
