# PicScript Loops and Randomization Demo
# Shows iteration and procedural generation

image width=800 height=600 background=#1a1a2e

# Starfield with random positions
layer "stars":
    for i in 0..100:
        x = rand(0, 800)
        y = rand(0, 600)
        size = rand(1, 3)
        circle x=x y=y radius=size fill=#ffffff

# Concentric circles
layer "circles":
    for i in 0..8:
        radius = 200 - i*20
        circle x=400 y=300 radius=radius fill=#16213e stroke=#0f3460 stroke-width=2

# Grid pattern
layer "grid":
    for row in 0..5:
        for col in 0..5:
            x = 550 + col*45
            y = 100 + row*45
            if (row + col) % 2 == 0:
                rect x=x y=y width=40 height=40 fill=#e94560
            else:
                rect x=x y=y width=40 height=40 fill=#533483

save "loops_demo.png"
