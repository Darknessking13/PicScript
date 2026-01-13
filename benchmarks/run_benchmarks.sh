#!/bin/bash
# PicScript Benchmark Suite - Easy Runner Script

set -e

echo "🚀 PicScript Benchmark Suite"
echo "=============================="
echo ""

# Colors
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Parse arguments
RUN_FAST=false
RUN_MEMORY=false
RUN_CHARTS=false

while [[ $# -gt 0 ]]; do
    case $1 in
        --fast)
            RUN_FAST=true
            shift
            ;;
        --memory)
            RUN_MEMORY=true
            shift
            ;;
        --charts)
            RUN_CHARTS=true
            shift
            ;;
        *)
            echo "Unknown option: $1"
            echo "Usage: ./run_benchmarks.sh [--fast] [--memory] [--charts]"
            exit 1
            ;;
    esac
done

# Check if picscript is built
if [ ! -f "target/release/picscript" ]; then
    echo -e "${YELLOW}Building PicScript...${NC}"
    cargo build --release
fi

if [ ! -f "target/release/picscript_bench" ]; then
    echo -e "${YELLOW}Building benchmark tools...${NC}"
    cargo build --release --bin picscript_bench
fi

if [ ! -f "target/release/picscript_charts" ]; then
    echo -e "${YELLOW}Building chart generator...${NC}"
    cargo build --release --bin picscript_charts
fi

echo -e "${GREEN}✓ Build complete${NC}"
echo ""

# Create results directory
mkdir -p benchmarks/results

# Determine iterations
if [ "$RUN_FAST" = true ]; then
    ITERATIONS=3
    WARMUP=1
    echo -e "${YELLOW}Running fast benchmarks (3 iterations, 1 warmup)${NC}"
else
    ITERATIONS=10
    WARMUP=3
    echo -e "${BLUE}Running standard benchmarks (10 iterations, 3 warmup)${NC}"
fi

# Run benchmarks
echo ""
echo "Running benchmark suite..."
echo ""

if [ "$RUN_MEMORY" = true ]; then
    cargo run --release --bin picscript_bench -- \
        --iterations $ITERATIONS \
        --warmup $WARMUP \
        --save-json \
        --profile-memory \
        --verbose
else
    cargo run --release --bin picscript_bench -- \
        --iterations $ITERATIONS \
        --warmup $WARMUP \
        --save-json \
        --verbose
fi

# Generate charts
if [ "$RUN_CHARTS" = true ] || [ "$RUN_FAST" = false ]; then
    echo ""
    echo "Generating visualization charts..."
    cargo run --release --bin picscript_charts
fi

echo ""
echo -e "${GREEN}========================================${NC}"
echo -e "${GREEN}✓ Benchmark suite complete!${NC}"
echo -e "${GREEN}========================================${NC}"
echo ""
echo "Results saved to: benchmarks/results/results.json"
echo "Charts: benchmarks/results/charts/index.html"
echo ""

if command -v xdg-open > /dev/null; then
    read -p "Open charts in browser? (y/n) " -n 1 -r
    echo ""
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        xdg-open benchmarks/results/charts/index.html
    fi
elif command -v open > /dev/null; then
    read -p "Open charts in browser? (y/n) " -n 1 -r
    echo ""
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        open benchmarks/results/charts/index.html
    fi
fi
