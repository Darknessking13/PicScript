# Benchmark: Basic Primitives - Ellipse
# Measures rendering performance for ellipses

image width=800 height=600 background=#ffffff

layer "ellipses":
    for i in 0..1000:
        x = 100 + (i % 20) * 30
        y = 100 + (i / 20) * 20
        ellipse x=x y=y width=50 height=30 fill=#0000ff
