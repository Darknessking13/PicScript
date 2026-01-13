# Benchmark: Image Size - Large
# 1920x1080, 1000 shapes

image width=1920 height=1080 background=#ffffff

layer "large":
    for i in 0..1000:
        x = rand(0, 1920)
        y = rand(0, 1080)
        color = rgb(rand(0,255), rand(0,255), rand(0,255))
        circle x=x y=y radius=25 fill=color
