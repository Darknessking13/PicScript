# PicScript Benchmark Suite

Comprehensive benchmark suite for measuring PicScript performance across various workloads.

## Quick Start

### Run Full Benchmark Suite

```bash
# Build benchmark tools
cargo build --release --bins

# Run all benchmarks with default settings
cargo run --release --bin picscript_bench

# Run with memory profiling
cargo run --release --bin picscript_bench -- --profile-memory

# Run specific category
cargo run --release --bin picscript_bench -- --category primitives

# Run with more iterations for accuracy
cargo run --release --bin picscript_bench -- --iterations 20 --verbose
```

### Run Criterion Benchmarks (Detailed Profiling)

```bash
# Run criterion benchmarks
cargo bench

# Run specific benchmark group
cargo bench --bench picscript_criterion primitives

# Generate flamegraph
cargo bench --bench picscript_criterion -- --profile-time=10
```

### Generate Visualization Charts

```bash
# First, run benchmarks to generate JSON results
cargo run --release --bin picscript_bench -- --save-json

# Then generate charts
cargo run --release --bin picscript_charts

# Open the generated HTML
# benchmarks/results/charts/index.html
```

## Command Options

### picscript_bench

```
PicScript Benchmark Suite

USAGE:
    picscript_bench [OPTIONS]

OPTIONS:
    -c, --category <CATEGORY>    Run specific benchmark category
    -i, --iterations <ITER>     Number of iterations per benchmark [default: 10]
    -w, --warmup <WARMUP>       Warmup iterations before measuring [default: 3]
    -s, --save-json             Save results to JSON file
    -h, --charts                Generate visualization charts
    -v, --verbose              Verbose output with per-iteration details
    -m, --profile-memory        Profile memory usage
    -f, --flamegraph           Generate flamegraph (requires pprof)
```

### Benchmark Categories

1. **primitives** - Basic shape rendering performance
   - Circle (1000 iterations)
   - Rect (1000 iterations)
   - Ellipse (1000 iterations)
   - Line (1000 iterations)
   - Polygon (1000 iterations)

2. **complexity** - Scene complexity scaling
   - Simple (10 primitives)
   - Medium (100 primitives)
   - Complex (1000 primitives)
   - Stress (10000 primitives)

3. **fill_types** - Different fill method performance
   - Solid fill (1000 shapes)
   - Linear gradient (100 shapes)
   - Radial gradient (100 shapes)

4. **layers** - Layer compositing overhead
   - Single layer (1000 shapes)
   - Multiple layers (5 layers × 200 shapes)
   - Many layers (20 layers × 50 shapes)
   - Layer with opacity

5. **sizes** - Image size impact on rendering
   - Small (256×256)
   - Medium (800×600)
   - Large (1920×1080)
   - 4K (3840×2160)

## Understanding Results

### Metrics

- **Time (ms)**: Average rendering time in milliseconds (lower is better)
- **Ops/sec**: Operations per second (higher is better)
- **Memory**: Peak memory usage during test (lower is better)

### What to Look For

1. **High render times** - Indicates potential bottlenecks in rendering pipeline
2. **Large standard deviation** - May indicate caching issues or inconsistent performance
3. **Memory spikes** - Could indicate memory leaks or inefficient allocations
4. **Poor scaling** - Performance degrades non-linearly with complexity

## Output Files

### JSON Results (`benchmarks/results/results.json`)

```json
{
  "timestamp": "2024-01-14T00:55:00Z",
  "version": "1.0.0",
  "system": {
    "os": "Windows",
    "os_version": "...",
    "host_name": "..."
  },
  "results": [
    {
      "name": "Circle 1000x",
      "category": "primitives",
      "iterations": 10,
      "time_mean_ms": 12.34,
      "time_std_dev_ms": 0.23,
      "time_min_ms": 11.98,
      "time_max_ms": 13.45,
      "memory_peak_mb": 1.2,
      "ops_per_sec": 81.0
    }
  ]
}
```

### HTML Charts (`benchmarks/results/charts/index.html`)

Interactive HTML report with:
- Bar charts comparing rendering times
- Performance tables
- Color-coded categories
- Responsive design

## Custom Benchmarks

Create your own benchmark scripts in `benchmarks/scripts/`:

```pic
image width=800 height=600 background=#ffffff

layer "test":
    for i in 0..1000:
        circle x=rand(0,800) y=rand(0,600) radius=20 fill=#ff0000
```

Then add to `benchmarks/bench_main.rs` in the `get_benchmarks()` function:

```rust
Benchmark {
    name: "My Custom Test".to_string(),
    category: "custom".to_string(),
    script_path: "benchmarks/scripts/my_test.psc".to_string(),
},
```

## CI Integration

Add to your CI pipeline to catch performance regressions:

```yaml
- name: Run benchmarks
  run: |
    cargo run --release --bin picscript_bench -- --save-json

- name: Check for regressions
  run: |
    # Compare with baseline results
    cargo install cargo-benchcmp
    cargo benchcmp baseline.json new.json
```

## Tips for Accurate Benchmarking

1. **Close other applications** - Reduce system noise
2. **Run multiple iterations** - More iterations = more reliable results
3. **Use release builds** - Debug builds are significantly slower
4. **Monitor CPU frequency** - Some systems throttle under load
5. **Check thermal throttling** - High temps can reduce performance
6. **Test on target hardware** - Results vary by CPU/GPU
7. **Run at consistent times** - Background processes affect results

## Troubleshooting

### Benchmark fails to compile
```bash
# Ensure all dependencies are installed
cargo install --locked

# Clean and rebuild
cargo clean
cargo build --release
```

### Charts don't generate
```bash
# Make sure JSON results exist
cargo run --release --bin picscript_bench -- --save-json

# Check file permissions
ls -la benchmarks/results/
```

### Memory profiling not working
```bash
# pprof may require system dependencies
# Ubuntu/Debian:
sudo apt-get install libunwind-dev

# macOS:
brew install libunwind-headers
```

## Benchmark Philosophy

This suite follows these principles:

1. **Reproducibility** - Same test, same results
2. **Realistic workloads** - Tests represent actual use cases
3. **Coverage** - Tests all major code paths
4. **Actionable** - Results guide optimization efforts

## Contributing

When optimizing PicScript:

1. Run benchmarks before changes (baseline)
2. Make your optimizations
3. Run benchmarks after changes
4. Compare results
5. Document improvements

Submit benchmark results with PRs to demonstrate performance gains!

## License

Same as PicScript - See project LICENSE file.
