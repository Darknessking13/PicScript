# Benchmark: Layer Compositing - Single Layer
# 1000 shapes in single layer

image width=800 height=600 background=#ffffff

layer "single":
    for i in 0..1000:
        x = rand(0, 800)
        y = rand(0, 600)
        color = rgb(rand(0,255), rand(0,255), rand(0,255))
        circle x=x y=y radius=15 fill=color
