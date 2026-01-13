# Benchmark: Basic Primitives - Circle
# Measures rendering performance for circles

image width=800 height=600 background=#ffffff

layer "circles":
    for i in 0..1000:
        x = 100 + (i % 20) * 30
        y = 100 + (i / 20) * 20
        circle x=x y=y radius=25 fill=#ff0000
