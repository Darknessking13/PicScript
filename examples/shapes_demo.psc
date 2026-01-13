# PicScript Shapes Demo
# Demonstrates all primitive shapes

image width=600 height=400 background=#f0f0f0

layer "shapes":
    # Rectangle with fill and stroke
    rect x=50 y=50 width=100 height=80 fill=#3498db stroke=#2980b9 stroke-width=3
    
    # Circle with radial gradient
    circle x=300 y=100 radius=50 fill=#e74c3c stroke=#c0392b stroke-width=2
    
    # Line
    line x1=400 y1=50 x2=550 y2=150 stroke=#2ecc71 stroke-width=3
    
    # Polygon (triangle)
    polygon points=[(50,200), (150,350), (250,200)] fill=#9b59b6 stroke=#8e44ad stroke-width=2
    
    # Text
    text x=300 y=250 content="PicScript!" size=28 color=#34495e
    
    # More circles to show variety
    circle x=480 y=280 radius=40 fill=#f39c12
    circle x=540 y=320 radius=25 fill=#1abc9c

save "shapes_demo.png"
