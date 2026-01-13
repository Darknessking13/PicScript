# Benchmark: Layer Compositing - Multiple Layers
# 5 layers, 200 shapes each

image width=800 height=600 background=#ffffff

layer "layer1":
    for i in 0..200:
        x = rand(0, 800)
        y = rand(0, 600)
        circle x=x y=y radius=15 fill=#ff0000

layer "layer2":
    for i in 0..200:
        x = rand(0, 800)
        y = rand(0, 600)
        circle x=x y=y radius=15 fill=#00ff00

layer "layer3":
    for i in 0..200:
        x = rand(0, 800)
        y = rand(0, 600)
        circle x=x y=y radius=15 fill=#0000ff

layer "layer4":
    for i in 0..200:
        x = rand(0, 800)
        y = rand(0, 600)
        circle x=x y=y radius=15 fill=#ffff00

layer "layer5":
    for i in 0..200:
        x = rand(0, 800)
        y = rand(0, 600)
        circle x=x y=y radius=15 fill=#ff00ff
