# Benchmark: Basic Primitives - Polygon
# Measures rendering performance for polygons

image width=800 height=600 background=#ffffff

layer "polygons":
    for i in 0..1000:
        cx = 100 + (i % 20) * 30
        cy = 100 + (i / 20) * 20
        points=[(cx, cy-15), (cx+15, cy), (cx, cy+15), (cx-15, cy)]
        polygon points=points fill=#ff00ff
