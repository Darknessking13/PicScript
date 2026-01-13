# PicScript Procedural Scene Example
# This script creates a procedural landscape with sky, ground, and trees

image width=800 height=600 background=#87ceeb

# Ground layer with gradient
layer "ground":
    rect x=0 y=500 width=800 height=100 fill=linear-gradient(start=#228B22,end=#006400,angle=90)

# Draw some trees
layer "trees":
    for i in 0..5:
        x = i*150 + 50
        y = 420
        # Tree trunk
        rect x=x y=y width=30 height=80 fill=#8B4513
        # Tree foliage
        circle x=x+15 y=y-30 radius=45 fill=#228B22

# Add some clouds
layer "clouds":
    circle x=100 y=80 radius=30 fill=#ffffff
    circle x=130 y=70 radius=35 fill=#ffffff
    circle x=160 y=85 radius=28 fill=#ffffff
    
    circle x=500 y=100 radius=25 fill=#ffffff
    circle x=530 y=90 radius=32 fill=#ffffff
    circle x=560 y=105 radius=22 fill=#ffffff

# Sun
layer "sun":
    circle x=700 y=80 radius=40 fill=#FFD700

# Title
layer "text":
    text x=250 y=30 content="Procedural Scene" size=32 color=#333333

save "procedural_scene.png"
