image width=800 height=800 background=#FFF8DC

layer "tail":
    polygon points=[(350, 550), (320, 500), (280, 480), (250, 470), (230, 480), (240, 510), (300, 560)] fill=#FFA500 stroke=#D68E00 stroke-width=2

layer "body":
    ellipse x=400 y=550 width=220 height=180 fill=#FFA500 stroke=#D68E00 stroke-width=2
    
    # Front paws
    ellipse x=340 y=620 width=50 height=40 fill=#FFE4B5 stroke=#D68E00 stroke-width=1
    ellipse x=460 y=620 width=50 height=40 fill=#FFE4B5 stroke=#D68E00 stroke-width=1

layer "head":
    # Main head
    circle x=400 y=320 radius=130 fill=#FFA500 stroke=#D68E00 stroke-width=2
    
    # Left ear (outer)
    polygon points=[(300, 220), (270, 120), (350, 180)] fill=#FFA500 stroke=#D68E00 stroke-width=2
    # Left ear (inner)
    polygon points=[(305, 215), (285, 140), (335, 185)] fill=#FFB6C1
    
    # Right ear (outer)
    polygon points=[(500, 220), (530, 120), (450, 180)] fill=#FFA500 stroke=#D68E00 stroke-width=2
    # Right ear (inner)
    polygon points=[(495, 215), (515, 140), (465, 185)] fill=#FFB6C1
    
    # Tabby stripes
    line x1=380 y1=210 x2=380 y2=260 stroke=#D68E00 stroke-width=2
    line x1=400 y1=205 x2=400 y2=255 stroke=#D68E00 stroke-width=2
    line x1=420 y1=210 x2=420 y2=260 stroke=#D68E00 stroke-width=2

layer "face":
    # Left eye (white)
    circle x=345 y=310 radius=35 fill=#FFFFFF stroke=#000000 stroke-width=1
    # Left iris
    circle x=345 y=310 radius=25 fill=#90EE90
    # Left pupil
    circle x=345 y=310 radius=12 fill=#000000
    # Left highlight
    circle x=338 y=305 radius=5 fill=#FFFFFF
    
    # Right eye (white)
    circle x=455 y=310 radius=35 fill=#FFFFFF stroke=#000000 stroke-width=1
    # Right iris
    circle x=455 y=310 radius=25 fill=#90EE90
    # Right pupil
    circle x=455 y=310 radius=12 fill=#000000
    # Right highlight
    circle x=448 y=305 radius=5 fill=#FFFFFF
    
    # Nose
    ellipse x=400 y=360 width=20 height=15 fill=#FFB6C1
    
    # Mouth
    line x1=400 y1=367 x2=400 y2=385 stroke=#000000 stroke-width=2
    line x1=400 y1=385 x2=385 y2=395 stroke=#000000 stroke-width=2
    line x1=400 y1=385 x2=415 y2=395 stroke=#000000 stroke-width=2
    
    # Left whiskers
    line x1=300 y1=350 x2=250 y2=340 stroke=#333333 stroke-width=1
    line x1=300 y1=360 x2=245 y2=360 stroke=#333333 stroke-width=1
    line x1=300 y1=370 x2=250 y2=380 stroke=#333333 stroke-width=1
    
    # Right whiskers
    line x1=500 y1=350 x2=550 y2=340 stroke=#333333 stroke-width=1
    line x1=500 y1=360 x2=555 y2=360 stroke=#333333 stroke-width=1
    line x1=500 y1=370 x2=550 y2=380 stroke=#333333 stroke-width=1

save "cat.png"
