# Benchmark: Fill Types - Radial Gradient
# 1000 shapes with radial gradient fill

image width=800 height=600 background=#ffffff

layer "radial_gradient":
    for i in 0..100:
        x = rand(50, 750)
        y = rand(50, 550)
        radius = rand(30, 80)
        start = rgb(rand(0,255), rand(0,255), rand(0,255))
        end = rgb(rand(0,255), rand(0,255), rand(0,255))
        circle x=x y=y radius=radius fill=radial-gradient(center=(x,y), radius=radius, start=start, end=end)
