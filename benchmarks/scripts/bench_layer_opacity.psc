# Benchmark: Layer Compositing - Opacity
# Layers with varying opacity

image width=800 height=600 background=#ffffff

layer "red" opacity=0.3:
    circle x=300 y=300 radius=200 fill=#ff0000

layer "green" opacity=0.5:
    circle x=400 y=300 radius=200 fill=#00ff00

layer "blue" opacity=0.7:
    circle x=500 y=300 radius=200 fill=#0000ff
