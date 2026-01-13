# Benchmark: Image Size - 4K
# 3840x2160, 1000 shapes

image width=3840 height=2160 background=#ffffff

layer "4k":
    for i in 0..1000:
        x = rand(0, 3840)
        y = rand(0, 2160)
        color = rgb(rand(0,255), rand(0,255), rand(0,255))
        circle x=x y=y radius=40 fill=color
