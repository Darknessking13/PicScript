# Benchmark: Basic Primitives - Line
# Measures rendering performance for lines

image width=800 height=600 background=#ffffff

layer "lines":
    for i in 0..1000:
        x1 = rand(0, 800)
        y1 = rand(0, 600)
        x2 = rand(0, 800)
        y2 = rand(0, 600)
        color = rgb(rand(0,255), rand(0,255), rand(0,255))
        line x1=x1 y1=y1 x2=x2 y2=y2 stroke=color stroke-width=2
