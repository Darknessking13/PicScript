@echo off
REM PicScript Benchmark Suite - Easy Runner Script for Windows

echo ======================================
echo PicScript Benchmark Suite
echo ======================================
echo.

REM Check if picscript is built
if not exist "target\release\picscript.exe" (
    echo Building PicScript...
    cargo build --release
)

if not exist "target\release\picscript_bench.exe" (
    echo Building benchmark tools...
    cargo build --release --bin picscript_bench
)

if not exist "target\release\picscript_charts.exe" (
    echo Building chart generator...
    cargo build --release --bin picscript_charts
)

echo Build complete.
echo.

REM Create results directory
if not exist "benchmarks\results" mkdir benchmarks\results

REM Run benchmarks
echo Running benchmark suite...
echo.

cargo run --release --bin picscript_bench -- --iterations 10 --warmup 3 --save-json --verbose

REM Generate charts
echo.
echo Generating visualization charts...
cargo run --release --bin picscript_charts

echo.
echo ======================================
echo Benchmark suite complete!
echo ======================================
echo.
echo Results saved to: benchmarks\results\results.json
echo Charts: benchmarks\results\charts\index.html
echo.

REM Ask to open results
set /p OPEN="Open charts in browser? (y/n): "
if /i "%OPEN%"=="y" (
    start benchmarks\results\charts\index.html
)

pause
