# Benchmark: Scene Complexity - Simple
# 10 primitives

image width=800 height=600 background=#ffffff

layer "simple":
    circle x=400 y=300 radius=200 fill=#ff0000
    circle x=350 y=250 radius=150 fill=#00ff00
    circle x=450 y=250 radius=150 fill=#0000ff
    rect x=200 y=400 width=400 height=100 fill=#ffff00
    rect x=300 y=100 width=200 height=80 fill=#ff00ff
    polygon points=[(400,150), (500,300), (400,450), (300,300)] fill=#00ffff
    line x1=100 y1=100 x2=700 y2=500 stroke=#000000 stroke-width=3
    line x1=700 y1=100 x2=100 y2=500 stroke=#000000 stroke-width=3
    text x=400 y=550 content="Simple Scene" size=24 color=#000000
    ellipse x=400 y=300 width=100 height=50 fill=#ffa500
