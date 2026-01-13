# Benchmark: Scene Complexity - Medium
# 100 primitives

image width=800 height=600 background=#ffffff

layer "medium":
    for i in 0..100:
        x = rand(50, 750)
        y = rand(50, 550)
        radius = rand(10, 50)
        color = rgb(rand(0,255), rand(0,255), rand(0,255))
        circle x=x y=y radius=radius fill=color
