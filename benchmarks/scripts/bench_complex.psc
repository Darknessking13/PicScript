# Benchmark: Scene Complexity - Complex
# 1000 primitives

image width=800 height=600 background=#ffffff

layer "complex":
    for i in 0..1000:
        x = rand(0, 800)
        y = rand(0, 600)
        radius = rand(5, 30)
        color = rgb(rand(0,255), rand(0,255), rand(0,255))
        circle x=x y=y radius=radius fill=color
