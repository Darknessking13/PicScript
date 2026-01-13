# Benchmark: Fill Types - Linear Gradient
# 1000 shapes with linear gradient fill

image width=800 height=600 background=#ffffff

layer "linear_gradient":
    for i in 0..100:
        x = rand(0, 700)
        y = rand(0, 500)
        width = rand(50, 100)
        height = rand(50, 100)
        start = rgb(rand(0,255), rand(0,255), rand(0,255))
        end = rgb(rand(0,255), rand(0,255), rand(0,255))
        angle = rand(0, 360)
        gradient = linear-gradient(start=start, end=end, angle=angle)
        rect x=x y=y width=width height=height fill=gradient
