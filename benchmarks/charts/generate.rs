use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
struct BenchmarkResult {
    name: String,
    category: String,
    time_mean_ms: f64,
    ops_per_sec: f64,
}

#[derive(Debug, Deserialize)]
struct BenchmarkRun {
    results: Vec<BenchmarkResult>,
}

fn generate_html_chart(results: &[BenchmarkResult]) -> String {
    let mut html = String::new();

    html.push_str(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>PicScript Benchmark Results</title>
    <style>
        body {
            font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
            max-width: 1200px;
            margin: 0 auto;
            padding: 20px;
            background: #f5f5f5;
        }
        h1 {
            color: #333;
            text-align: center;
            border-bottom: 3px solid #4CAF50;
            padding-bottom: 10px;
        }
        h2 {
            color: #444;
            margin-top: 30px;
            border-left: 4px solid #2196F3;
            padding-left: 10px;
        }
        .chart-container {
            background: white;
            padding: 20px;
            border-radius: 8px;
            box-shadow: 0 2px 4px rgba(0,0,0,0.1);
            margin-bottom: 30px;
        }
        .bar-chart {
            display: flex;
            flex-direction: column;
            gap: 10px;
        }
        .bar-row {
            display: flex;
            align-items: center;
            gap: 10px;
        }
        .bar-label {
            width: 200px;
            text-align: right;
            font-size: 12px;
            color: #666;
        }
        .bar-container {
            flex-grow: 1;
            background: #f0f0f0;
            height: 30px;
            border-radius: 4px;
            overflow: hidden;
            position: relative;
        }
        .bar {
            height: 100%;
            background: linear-gradient(90deg, #4CAF50, #8BC34A);
            display: flex;
            align-items: center;
            padding-left: 10px;
            color: white;
            font-size: 11px;
            font-weight: bold;
            transition: width 0.5s ease;
        }
        .bar-value {
            position: absolute;
            right: 5px;
            top: 50%;
            transform: translateY(-50%);
            color: #333;
            font-size: 11px;
            font-weight: bold;
        }
        .stats-table {
            width: 100%;
            border-collapse: collapse;
            margin-top: 15px;
        }
        .stats-table th,
        .stats-table td {
            border: 1px solid #ddd;
            padding: 8px;
            text-align: left;
        }
        .stats-table th {
            background: #4CAF50;
            color: white;
        }
        .stats-table tr:nth-child(even) {
            background: #f9f9f9;
        }
        .category-card {
            margin-bottom: 20px;
            border: 1px solid #ddd;
            border-radius: 8px;
            overflow: hidden;
        }
        .category-header {
            background: #2196F3;
            color: white;
            padding: 10px 15px;
            font-weight: bold;
        }
        .category-content {
            padding: 15px;
        }
        .summary {
            background: #fff3e0;
            border-left: 4px solid #ff9800;
            padding: 15px;
            margin: 20px 0;
            border-radius: 4px;
        }
    </style>
</head>
<body>
    <h1>🚀 PicScript Benchmark Results</h1>
    <div class="summary">
        <strong>Summary:</strong> This report shows the performance of PicScript across various workloads.
        Lower times are better. Speed is measured in operations per second.
    </div>
"#);

    // Group by category
    let mut categories: Vec<String> = results.iter().map(|r| r.category.clone()).collect();
    categories.sort();
    categories.dedup();

    for category in &categories {
        let category_results: Vec<&BenchmarkResult> =
            results.iter().filter(|r| &r.category == category).collect();

        if category_results.is_empty() {
            continue;
        }

        html.push_str(&format!(
            r#"
    <div class="category-card">
        <div class="category-header">{}</div>
        <div class="category-content">
            <h2>Rendering Time (lower is better)</h2>
            <div class="chart-container">
                <div class="bar-chart">
"#,
            category
        ));

        // Find max time for scaling
        let max_time = category_results
            .iter()
            .map(|r| r.time_mean_ms)
            .fold(f64::NEG_INFINITY, f64::max);

        for result in &category_results {
            let bar_width = (result.time_mean_ms / max_time) * 100.0;
            html.push_str(&format!(
                r#"
                    <div class="bar-row">
                        <div class="bar-label">{}</div>
                        <div class="bar-container">
                            <div class="bar" style="width: {:.1}%">
                                <span class="bar-value">{:.2} ms</span>
                            </div>
                        </div>
                    </div>
"#,
                result.name, bar_width, result.time_mean_ms
            ));
        }

        html.push_str(
            r#"
                </div>
            </div>
            <h2>Performance Table</h2>
            <table class="stats-table">
                <thead>
                    <tr>
                        <th>Test</th>
                        <th>Time (ms)</th>
                        <th>Speed (ops/s)</th>
                    </tr>
                </thead>
                <tbody>
"#,
        );

        for result in &category_results {
            html.push_str(&format!(
                r#"
                    <tr>
                        <td>{}</td>
                        <td>{:.2}</td>
                        <td>{:.1}</td>
                    </tr>
"#,
                result.name, result.time_mean_ms, result.ops_per_sec
            ));
        }

        html.push_str(
            r#"
                </tbody>
            </table>
        </div>
    </div>
"#,
        );
    }

    html.push_str(
        r#"
    <div class="summary">
        <strong>Tips for Optimization:</strong>
        <ul>
            <li>Focus on tests with high render times</li>
            <li>Compare changes using these baseline results</li>
            <li>Memory profiling can reveal allocation hotspots</li>
        </ul>
    </div>
</body>
</html>
"#,
    );

    html
}

pub fn generate_charts(
    json_path: &str,
    output_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Read JSON results
    let json_content = fs::read_to_string(json_path)?;
    let run: BenchmarkRun = serde_json::from_str(&json_content)?;

    // Generate HTML
    let html = generate_html_chart(&run.results);

    // Write HTML
    fs::write(output_path, &html)?;

    println!("✓ Charts generated: {}", output_path);

    Ok(())
}

fn main() {
    println!("PicScript Chart Generator");
    println!("========================\n");

    let json_path = "benchmarks/results/results.json";
    let output_path = "benchmarks/results/charts/index.html";

    match generate_charts(json_path, output_path) {
        Ok(_) => {
            println!("\n✓ Chart generation complete!");
            println!("  Open {} in your browser to view results", output_path);
        }
        Err(e) => {
            eprintln!("Error generating charts: {}", e);
        }
    }
}
