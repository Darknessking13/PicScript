# PicScript User Guide

PicScript is a modern, declarative image generation language designed for programmers and artists. It combines valid syntax for primitives with powerful control flow features.

## Getting Started

A basic PicScript file looks like this:

```picscript
image width=800 height=600 background=#ffffff

# Draw a red circle
circle x=400 y=300 radius=100 fill=red
```

## Language Features

### Coordinates & Units
PicScript uses a standard Cartesian coordinate system where `(0,0)` is the top-left corner.
*   `x`: Horizontal position (increases right)
*   `y`: Vertical position (increases down)
*   All numbers are floating-point values.

### Colors
Colors can be specified in multiple formats:
*   **Named:** `red`, `blue`, `skyblue`, `transparent`, etc.
*   **Hex:** `#FF0000` (RGB), `#FF000080` (RGBA)
*   **Function:** `rgb(255, 0, 0)`, `rgba(255, 0, 0, 0.5)`

### Gradients
You can create gradients for `fill` and `stroke` properties:
*   **Linear:** `linear-gradient(start=red, end=blue, angle=45)`
*   **Radial:** `radial-gradient(center_x=400, center_y=300, radius=200, start=white, end=black)`

### Layers
Layers allow you to organize your drawing and use blend modes.

```picscript
layer "background":
    rect x=0 y=0 width=800 height=600 fill=black

layer "foreground":
    opacity 0.8
    blend overlay
    circle x=400 y=300 radius=50 fill=white
```

Supported blend modes: `normal`, `multiply`, `screen`, `overlay`.

### Control Flow

#### Loops
Use `for` loops to repeat actions.

```picscript
for i in 0..10:
    circle x=i*80 y=300 radius=30 fill=blue
```

#### Conditionals
Use `if` statements for logic.

```picscript
if i % 2 == 0:
    fill = red
else:
    fill = blue
```

### Variables
You can define variables to reuse values.

```picscript
let center_x = 400
let radius = 100
circle x=center_x y=300 radius=radius
```

### Functions
Define reusable blocks of code.

```picscript
fn draw_star(cx, cy, size):
    # logic to draw star
    circle x=cx y=cy radius=size

draw_star(100, 100, 50)
```
