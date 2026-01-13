# Benchmark: Scene Complexity - Stress
# 10000 primitives

image width=800 height=600 background=#1a1a2e

layer "stress":
    for i in 0..10000:
        x = rand(0, 800)
        y = rand(0, 600)
        radius = rand(1, 10)
        color = rgb(rand(0,255), rand(0,255), rand(0,255))
        circle x=x y=y radius=radius fill=color
