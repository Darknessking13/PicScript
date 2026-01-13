# Benchmark: Layer Compositing - Many Layers
# 20 layers, 50 shapes each

image width=800 height=600 background=#ffffff

for layer_idx in 0..20:
    layer_name = "layer_" + layer_idx
    r = rand(0, 255)
    g = rand(0, 255)
    b = rand(0, 255)
    color = rgb(r, g, b)
    
    layer layer_name:
        for i in 0..50:
            x = rand(0, 800)
            y = rand(0, 600)
            circle x=x y=y radius=15 fill=color
