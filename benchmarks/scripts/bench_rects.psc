# Benchmark: Basic Primitives - Rect
# Measures rendering performance for rectangles

image width=800 height=600 background=#ffffff

layer "rects":
    for i in 0..1000:
        x = 100 + (i % 20) * 30
        y = 100 + (i / 20) * 20
        rect x=x y=y width=50 height=30 fill=#00ff00
