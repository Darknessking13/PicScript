use criterion::{black_box, criterion_group, criterion_main, Criterion};
use picscript::{Interpreter, Lexer, Parser, Renderer};

fn benchmark_primitives(c: &mut Criterion) {
    let mut group = c.benchmark_group("primitives");

    // Circle benchmark
    group.bench_function("circle_1000", |b| {
        let source = r#"
image width=800 height=600 background=#ffffff
layer "circles":
    for i in 0..1000:
        circle x=400 y=300 radius=25 fill=#ff0000
"#;
        b.iter(|| {
            let mut lexer = Lexer::new(black_box(source));
            let tokens = lexer.tokenize().unwrap();
            let mut parser = Parser::new(tokens);
            let program = parser.parse().unwrap();
            let mut interpreter = Interpreter::new();
            let commands = interpreter.evaluate(black_box(&program)).unwrap();
            let mut renderer = Renderer::default();
            renderer.render(black_box(&commands)).unwrap();
        })
    });

    // Rect benchmark
    group.bench_function("rect_1000", |b| {
        let source = r#"
image width=800 height=600 background=#ffffff
layer "rects":
    for i in 0..1000:
        rect x=400 y=300 width=50 height=30 fill=#00ff00
"#;
        b.iter(|| {
            let mut lexer = Lexer::new(black_box(source));
            let tokens = lexer.tokenize().unwrap();
            let mut parser = Parser::new(tokens);
            let program = parser.parse().unwrap();
            let mut interpreter = Interpreter::new();
            let commands = interpreter.evaluate(black_box(&program)).unwrap();
            let mut renderer = Renderer::default();
            renderer.render(black_box(&commands)).unwrap();
        })
    });

    group.finish();
}

fn benchmark_complexity(c: &mut Criterion) {
    let mut group = c.benchmark_group("complexity");

    // Simple scene
    group.bench_function("simple_10", |b| {
        let source = r#"
image width=800 height=600 background=#ffffff
layer "simple":
    circle x=400 y=300 radius=200 fill=#ff0000
    circle x=350 y=250 radius=150 fill=#00ff00
    circle x=450 y=250 radius=150 fill=#0000ff
    rect x=200 y=400 width=400 height=100 fill=#ffff00
    rect x=300 y=100 width=200 height=80 fill=#ff00ff
    polygon points=[(400,150), (500,300), (400,450), (300,300)] fill=#00ffff
    line x1=100 y1=100 x2=700 y2=500 stroke=#000000 stroke-width=3
    line x1=700 y1=100 x2=100 y2=500 stroke=#000000 stroke-width=3
    ellipse x=400 y=300 width=100 height=50 fill=#ffa500
"#;
        b.iter(|| {
            let mut lexer = Lexer::new(black_box(source));
            let tokens = lexer.tokenize().unwrap();
            let mut parser = Parser::new(tokens);
            let program = parser.parse().unwrap();
            let mut interpreter = Interpreter::new();
            let commands = interpreter.evaluate(black_box(&program)).unwrap();
            let mut renderer = Renderer::default();
            renderer.render(black_box(&commands)).unwrap();
        })
    });

    // Complex scene
    group.bench_function("complex_1000", |b| {
        let source = r#"
image width=800 height=600 background=#ffffff
layer "complex":
    for i in 0..1000:
        circle x=400 y=300 radius=20 fill=#ff0000
"#;
        b.iter(|| {
            let mut lexer = Lexer::new(black_box(source));
            let tokens = lexer.tokenize().unwrap();
            let mut parser = Parser::new(tokens);
            let program = parser.parse().unwrap();
            let mut interpreter = Interpreter::new();
            let commands = interpreter.evaluate(black_box(&program)).unwrap();
            let mut renderer = Renderer::default();
            renderer.render(black_box(&commands)).unwrap();
        })
    });

    group.finish();
}

fn benchmark_layers(c: &mut Criterion) {
    let mut group = c.benchmark_group("layers");

    // Single layer
    group.bench_function("single_layer", |b| {
        let source = r#"
image width=800 height=600 background=#ffffff
layer "single":
    for i in 0..1000:
        circle x=400 y=300 radius=15 fill=#ff0000
"#;
        b.iter(|| {
            let mut lexer = Lexer::new(black_box(source));
            let tokens = lexer.tokenize().unwrap();
            let mut parser = Parser::new(tokens);
            let program = parser.parse().unwrap();
            let mut interpreter = Interpreter::new();
            let commands = interpreter.evaluate(black_box(&program)).unwrap();
            let mut renderer = Renderer::default();
            renderer.render(black_box(&commands)).unwrap();
        })
    });

    // Multiple layers
    group.bench_function("multiple_layers", |b| {
        let source = r#"
image width=800 height=600 background=#ffffff
layer "layer1":
    for i in 0..200:
        circle x=400 y=300 radius=15 fill=#ff0000
layer "layer2":
    for i in 0..200:
        circle x=400 y=300 radius=15 fill=#00ff00
layer "layer3":
    for i in 0..200:
        circle x=400 y=300 radius=15 fill=#0000ff
layer "layer4":
    for i in 0..200:
        circle x=400 y=300 radius=15 fill=#ffff00
layer "layer5":
    for i in 0..200:
        circle x=400 y=300 radius=15 fill=#ff00ff
"#;
        b.iter(|| {
            let mut lexer = Lexer::new(black_box(source));
            let tokens = lexer.tokenize().unwrap();
            let mut parser = Parser::new(tokens);
            let program = parser.parse().unwrap();
            let mut interpreter = Interpreter::new();
            let commands = interpreter.evaluate(black_box(&program)).unwrap();
            let mut renderer = Renderer::default();
            renderer.render(black_box(&commands)).unwrap();
        })
    });

    group.finish();
}

criterion_group!(
    benches,
    benchmark_primitives,
    benchmark_complexity,
    benchmark_layers
);
criterion_main!(benches);
