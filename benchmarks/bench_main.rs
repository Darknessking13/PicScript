use chrono::Utc;
use clap::Parser;
use picscript::{Interpreter, Lexer, Parser, Renderer};
use serde::{Deserialize, Serialize};
use serde_json;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};
use sysinfo::{System, SystemExt};

#[derive(Parser, Debug)]
#[command(name = "picscript_bench")]
#[command(about = "PicScript Benchmark Suite", long_about = None)]
struct Args {
    /// Run specific benchmark category
    #[arg(short, long)]
    category: Option<String>,

    /// Number of iterations for each benchmark
    #[arg(short, long, default_value_t = 10)]
    iterations: usize,

    /// Warmup iterations before measuring
    #[arg(short, long, default_value_t = 3)]
    warmup: usize,

    /// Save results to JSON file
    #[arg(short, long)]
    save_json: bool,

    /// Generate visualization charts
    #[arg(short, long)]
    charts: bool,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Profile memory usage
    #[arg(long)]
    profile_memory: bool,

    /// Generate flamegraph
    #[arg(long)]
    flamegraph: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BenchmarkResult {
    name: String,
    category: String,
    iterations: usize,
    time_mean_ms: f64,
    time_std_dev_ms: f64,
    time_min_ms: f64,
    time_max_ms: f64,
    memory_peak_mb: Option<f64>,
    ops_per_sec: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BenchmarkRun {
    timestamp: String,
    version: String,
    system: HashMap<String, String>,
    results: Vec<BenchmarkResult>,
}

#[derive(Clone)]
struct Benchmark {
    name: String,
    category: String,
    script_path: String,
}

fn get_benchmarks() -> Vec<Benchmark> {
    vec![
        // Basic Primitives
        Benchmark {
            name: "Circle 1000x".to_string(),
            category: "primitives".to_string(),
            script_path: "benchmarks/scripts/bench_circles.psc".to_string(),
        },
        Benchmark {
            name: "Rect 1000x".to_string(),
            category: "primitives".to_string(),
            script_path: "benchmarks/scripts/bench_rects.psc".to_string(),
        },
        Benchmark {
            name: "Ellipse 1000x".to_string(),
            category: "primitives".to_string(),
            script_path: "benchmarks/scripts/bench_ellipses.psc".to_string(),
        },
        Benchmark {
            name: "Line 1000x".to_string(),
            category: "primitives".to_string(),
            script_path: "benchmarks/scripts/bench_lines.psc".to_string(),
        },
        Benchmark {
            name: "Polygon 1000x".to_string(),
            category: "primitives".to_string(),
            script_path: "benchmarks/scripts/bench_polygons.psc".to_string(),
        },
        // Scene Complexity
        Benchmark {
            name: "Simple (10)".to_string(),
            category: "complexity".to_string(),
            script_path: "benchmarks/scripts/bench_simple.psc".to_string(),
        },
        Benchmark {
            name: "Medium (100)".to_string(),
            category: "complexity".to_string(),
            script_path: "benchmarks/scripts/bench_medium.psc".to_string(),
        },
        Benchmark {
            name: "Complex (1000)".to_string(),
            category: "complexity".to_string(),
            script_path: "benchmarks/scripts/bench_complex.psc".to_string(),
        },
        Benchmark {
            name: "Stress (10000)".to_string(),
            category: "complexity".to_string(),
            script_path: "benchmarks/scripts/bench_stress.psc".to_string(),
        },
        // Fill Types
        Benchmark {
            name: "Solid Fill 1000x".to_string(),
            category: "fill_types".to_string(),
            script_path: "benchmarks/scripts/bench_fill_solid.psc".to_string(),
        },
        Benchmark {
            name: "Linear Gradient 100x".to_string(),
            category: "fill_types".to_string(),
            script_path: "benchmarks/scripts/bench_fill_linear.psc".to_string(),
        },
        Benchmark {
            name: "Radial Gradient 100x".to_string(),
            category: "fill_types".to_string(),
            script_path: "benchmarks/scripts/bench_fill_radial.psc".to_string(),
        },
        // Layer Compositing
        Benchmark {
            name: "Single Layer".to_string(),
            category: "layers".to_string(),
            script_path: "benchmarks/scripts/bench_layer_single.psc".to_string(),
        },
        Benchmark {
            name: "Multiple Layers (5)".to_string(),
            category: "layers".to_string(),
            script_path: "benchmarks/scripts/bench_layer_multiple.psc".to_string(),
        },
        Benchmark {
            name: "Many Layers (20)".to_string(),
            category: "layers".to_string(),
            script_path: "benchmarks/scripts/bench_layer_many.psc".to_string(),
        },
        Benchmark {
            name: "Layer Opacity".to_string(),
            category: "layers".to_string(),
            script_path: "benchmarks/scripts/bench_layer_opacity.psc".to_string(),
        },
        // Image Sizes
        Benchmark {
            name: "Small (256x256)".to_string(),
            category: "sizes".to_string(),
            script_path: "benchmarks/scripts/bench_size_small.psc".to_string(),
        },
        Benchmark {
            name: "Medium (800x600)".to_string(),
            category: "sizes".to_string(),
            script_path: "benchmarks/scripts/bench_size_medium.psc".to_string(),
        },
        Benchmark {
            name: "Large (1920x1080)".to_string(),
            category: "sizes".to_string(),
            script_path: "benchmarks/scripts/bench_size_large.psc".to_string(),
        },
        Benchmark {
            name: "4K (3840x2160)".to_string(),
            category: "sizes".to_string(),
            script_path: "benchmarks/scripts/bench_size_4k.psc".to_string(),
        },
    ]
}

fn run_benchmark(bench: &Benchmark, args: &Args) -> BenchmarkResult {
    println!("\n  {} ...", bench.name);

    // Read script
    let source = match fs::read_to_string(&bench.script_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("    ERROR: Failed to read {}: {}", bench.script_path, e);
            return BenchmarkResult {
                name: bench.name.clone(),
                category: bench.category.clone(),
                iterations: 0,
                time_mean_ms: 0.0,
                time_std_dev_ms: 0.0,
                time_min_ms: 0.0,
                time_max_ms: 0.0,
                memory_peak_mb: None,
                ops_per_sec: 0.0,
            };
        }
    };

    // Warmup iterations
    for _ in 0..args.warmup {
        run_once(&source, &bench.script_path);
    }

    // Actual benchmark iterations
    let mut times: Vec<Duration> = Vec::with_capacity(args.iterations);
    let mut memory_peaks: Vec<f64> = Vec::with_capacity(args.iterations);

    for i in 0..args.iterations {
        if args.profile_memory {
            let mut sys = System::new_all();
            sys.refresh_all();
            let start_mem = sys.used_memory();

            let duration = run_once(&source, &bench.script_path);
            sys.refresh_all();
            let end_mem = sys.used_memory();
            memory_peaks.push((end_mem - start_mem) as f64 / 1024.0 / 1024.0);

            times.push(duration);

            if args.verbose {
                println!(
                    "    Iteration {}: {:.2} ms, {:.2} MB",
                    i + 1,
                    duration.as_secs_f64() * 1000.0,
                    (end_mem - start_mem) as f64 / 1024.0 / 1024.0
                );
            }
        } else {
            let duration = run_once(&source, &bench.script_path);
            times.push(duration);

            if args.verbose {
                println!(
                    "    Iteration {}: {:.2} ms",
                    i + 1,
                    duration.as_secs_f64() * 1000.0
                );
            }
        }
    }

    // Calculate statistics
    let time_ms: Vec<f64> = times.iter().map(|t| t.as_secs_f64() * 1000.0).collect();
    let mean = time_ms.iter().sum::<f64>() / time_ms.len() as f64;
    let std_dev =
        (time_ms.iter().map(|t| (t - mean).powi(2)).sum::<f64>() / time_ms.len() as f64).sqrt();
    let min = time_ms.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = time_ms.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let ops_per_sec = if mean > 0.0 { 1000.0 / mean } else { 0.0 };

    let memory_peak = if args.profile_memory && !memory_peaks.is_empty() {
        Some(memory_peaks.iter().sum::<f64>() / memory_peaks.len() as f64)
    } else {
        None
    };

    println!(
        "    Result: {:.2} ms ± {:.2} ms (min: {:.2}, max: {:.2})",
        mean, std_dev, min, max
    );
    if let Some(mem) = memory_peak {
        println!("    Memory: {:.2} MB", mem);
    }
    println!("    Speed: {:.1} ops/sec", ops_per_sec);

    BenchmarkResult {
        name: bench.name.clone(),
        category: bench.category.clone(),
        iterations: args.iterations,
        time_mean_ms: mean,
        time_std_dev_ms: std_dev,
        time_min_ms: min,
        time_max_ms: max,
        memory_peak_mb: memory_peak,
        ops_per_sec,
    }
}

fn run_once(source: &str, script_path: &str) -> Duration {
    let input_path = Path::new(script_path);
    let base_path = input_path.to_str();

    let start = Instant::now();

    // Tokenize
    let mut lexer = Lexer::new(source);
    let tokens = match lexer.tokenize() {
        Ok(t) => t,
        Err(_) => return Duration::from_millis(0),
    };

    // Parse
    let mut parser = Parser::new(tokens);
    let program = match parser.parse() {
        Ok(p) => p,
        Err(_) => return Duration::from_millis(0),
    };

    // Interpret
    let mut interpreter = if let Some(path) = base_path {
        Interpreter::new().with_base_path(path)
    } else {
        Interpreter::new()
    };

    let commands = match interpreter.evaluate(&program) {
        Ok(c) => c,
        Err(_) => return Duration::from_millis(0),
    };

    // Render
    let mut renderer = if let Some(path) = base_path {
        Renderer::default().with_base_path(path)
    } else {
        Renderer::default()
    };

    let _ = renderer.render(&commands);

    start.elapsed()
}

fn print_summary(results: &[BenchmarkResult]) {
    println!("\n╔════════════════════════════════════════════════════════════════╗");
    println!("║                    BENCHMARK SUMMARY                              ║");
    println!("╠════════════════════════════════════════════════════════════════╣");

    let mut categories: Vec<String> = results.iter().map(|r| r.category.clone()).collect();
    categories.sort();
    categories.dedup();

    for category in &categories {
        println!("\n╟─ {} {} ║", category, " ".repeat(40 - category.len()));
        println!("╠════════════════════════════════════════════════════════════════╣");
        println!(
            "║ {:<30} {:>12} {:>15} {:>10} ║",
            "Test", "Time (ms)", "Speed (ops/s)", "Memory"
        );

        let category_results: Vec<&BenchmarkResult> =
            results.iter().filter(|r| &r.category == category).collect();

        for result in &category_results {
            let mem_str = match result.memory_peak_mb {
                Some(m) => format!("{:.1} MB", m),
                None => "N/A".to_string(),
            };
            println!(
                "║ {:<30} {:>12.2} {:>15.1} {:>10} ║",
                result.name, result.time_mean_ms, result.ops_per_sec, mem_str
            );
        }
    }

    println!("\n╚════════════════════════════════════════════════════════════════╝");
}

fn save_results(
    results: &[BenchmarkResult],
    args: &Args,
) -> Result<(), Box<dyn std::error::Error>> {
    // Create results directory
    fs::create_dir_all("benchmarks/results")?;

    let mut sys = System::new();
    sys.refresh_system();

    let mut system_info = HashMap::new();
    system_info.insert(
        "os".to_string(),
        sys.name().unwrap_or_else(|| "Unknown".to_string()),
    );
    system_info.insert(
        "os_version".to_string(),
        sys.os_version().unwrap_or_else(|| "Unknown".to_string()),
    );
    system_info.insert(
        "host_name".to_string(),
        sys.host_name().unwrap_or_else(|| "Unknown".to_string()),
    );

    let run = BenchmarkRun {
        timestamp: chrono::Utc::now().to_rfc3339(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        system: system_info,
        results: results.to_vec(),
    };

    let json = serde_json::to_string_pretty(&run)?;
    fs::write("benchmarks/results/results.json", &json)?;

    println!("\n✓ Results saved to: benchmarks/results/results.json");

    Ok(())
}

fn main() {
    let args = Args::parse();

    println!("╔════════════════════════════════════════════════════════════════╗");
    println!(
        "║             PicScript Benchmark Suite v{}                     ║",
        env!("CARGO_PKG_VERSION")
    );
    println!("╠════════════════════════════════════════════════════════════════╣");
    println!("║ Iterations: {:>46} ║", args.iterations);
    println!("║ Warmup:     {:>46} ║", args.warmup);
    if args.profile_memory {
        println!("║ Memory:     {:>46} ║", "Enabled");
    }
    println!("╚════════════════════════════════════════════════════════════════╝");

    let benchmarks = get_benchmarks();
    let filtered: Vec<Benchmark> = if let Some(category) = &args.category {
        benchmarks
            .iter()
            .filter(|b| &b.category == category)
            .cloned()
            .collect()
    } else {
        benchmarks
    };

    println!("\nRunning {} benchmarks...", filtered.len());

    let mut results = Vec::new();
    for bench in &filtered {
        let result = run_benchmark(bench, &args);
        results.push(result);
    }

    print_summary(&results);

    if args.save_json {
        if let Err(e) = save_results(&results, &args) {
            eprintln!("Error saving results: {}", e);
        }
    }

    if args.charts {
        println!("\nNote: Chart generation requires additional implementation.");
        println!("See charts/generate.rs for details.");
    }

    if args.flamegraph {
        println!("\nNote: Flamegraph generation requires pprof integration.");
        println!("Run with: cargo bench -- --profile-time=10");
    }

    println!("\n✓ Benchmark suite complete!");
}
