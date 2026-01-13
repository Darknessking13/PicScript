# Benchmark: Image Size - Small
# 256x256, 1000 shapes

image width=256 height=256 background=#ffffff

layer "small":
    for i in 0..1000:
        x = rand(0, 256)
        y = rand(0, 256)
        color = rgb(rand(0,255), rand(0,255), rand(0,255))
        circle x=x y=y radius=10 fill=color
